use std::{
    borrow::Borrow,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

use futures::{
    StreamExt,
    channel::mpsc::{UnboundedSender, unbounded},
};
use gpui::{
    ClickEvent, Context, Div, MouseButton, Stateful, Task, div, prelude::*, px, relative, rgba,
};
use serde_json::Value;

use super::{
    browser::Browser,
    context_menu::Target,
    icon::Icon,
    surface::{Colors, tint},
    toolbar::icon_button,
};
use crate::{
    download::{Download, Meter, shelf},
    pages::downloads_payload,
    storage::downloads as stored_downloads,
    stream_download::{Stream, download_stream},
    webview::Transfer,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Pause,
    Resume,
    Cancel,
}

enum Source {
    Page(Transfer),
    Stream(Stream),
    Recorded,
}

struct Entry {
    id: DownloadId,
    source: Source,
    download: Download,
    meter: Meter,
}

pub struct Downloads {
    entries: Vec<Entry>,
    next_id: u64,
    storage: Option<PathBuf>,
    changes: UnboundedSender<()>,
    _pump: Task<()>,
}

const PROGRESS_HEIGHT_PX: f32 = 4.0;
const REFRESH_INTERVAL: Duration = Duration::from_millis(150);

fn launch(command: &mut Command) {
    if let Err(error) = command.spawn() {
        eprintln!("magpie: could not open Explorer: {error}");
    }
}

pub fn open_file(path: &Path) {
    launch(Command::new("explorer").arg(path));
}

pub fn show_in_folder(path: &Path) {
    let select = format!("/select,\"{}\"", path.display());
    launch(Command::new("explorer").raw_arg(select));
}

impl Source {
    fn snapshot(&self) -> Option<Download> {
        match self {
            Source::Page(transfer) => transfer
                .download()
                .inspect_err(|error| eprintln!("magpie: could not read a download: {error}"))
                .ok(),
            Source::Stream(stream) => Some(stream.download()),
            Source::Recorded => None,
        }
    }

    fn control(&self, control: Control) {
        match (self, control) {
            (Source::Page(transfer), Control::Pause) => transfer.pause(),
            (Source::Page(transfer), Control::Resume) => transfer.resume(),
            (Source::Page(transfer), Control::Cancel) => transfer.cancel(),
            (Source::Stream(stream), Control::Cancel) => stream.cancel(),
            (Source::Stream(_), Control::Pause | Control::Resume) | (Source::Recorded, _) => {}
        }
    }
}

impl Borrow<Download> for Entry {
    fn borrow(&self) -> &Download {
        &self.download
    }
}

impl Downloads {
    pub fn new(storage: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let initial = storage
            .as_deref()
            .and_then(|path| {
                stored_downloads::load(path)
                    .inspect_err(|error| eprintln!("magpie: could not read downloads: {error}"))
                    .ok()
            })
            .unwrap_or_default();
        let next_id = initial.len() as u64;
        let entries = initial
            .into_iter()
            .enumerate()
            .map(|(index, download)| Entry {
                id: DownloadId(index as u64),
                source: Source::Recorded,
                download,
                meter: Meter::default(),
            })
            .collect();
        let (changes, mut received) = unbounded();
        let pump = cx.spawn(async move |downloads, cx| {
            while received.next().await.is_some() {
                cx.background_executor().timer(REFRESH_INTERVAL).await;
                while received.try_recv().is_ok() {}
                if downloads.update(cx, Self::refresh).is_err() {
                    return;
                }
            }
        });
        Self {
            entries,
            next_id,
            storage,
            changes,
            _pump: pump,
        }
    }

    fn persist(&self) {
        let Some(path) = &self.storage else {
            return;
        };
        let list: Vec<Download> = self
            .entries
            .iter()
            .map(|entry| entry.download.clone())
            .collect();
        if let Err(error) = stored_downloads::save(path, &list) {
            eprintln!("magpie: could not save downloads: {error}");
        }
    }

    pub fn track(&mut self, transfer: Transfer, cx: &mut Context<Self>) -> Option<DownloadId> {
        let changes = self.changes.clone();
        let watched = transfer.watch(move || {
            changes.unbounded_send(()).ok();
        });
        if let Err(error) = watched {
            eprintln!("magpie: could not follow a download: {error}");
        }
        self.insert(Source::Page(transfer), cx)
    }

    pub fn stream(
        &mut self,
        page_url: &str,
        target_dir: &Path,
        cx: &mut Context<Self>,
    ) -> Option<DownloadId> {
        let changes = self.changes.clone();
        let stream = download_stream(page_url, target_dir, move |_| {
            changes.unbounded_send(()).ok();
        });
        self.insert(Source::Stream(stream), cx)
    }

    fn insert(&mut self, source: Source, cx: &mut Context<Self>) -> Option<DownloadId> {
        let download = source.snapshot()?;
        let id = DownloadId(self.next_id);
        self.next_id += 1;
        self.entries.insert(
            0,
            Entry {
                id,
                source,
                download,
                meter: Meter::default(),
            },
        );
        self.persist();
        cx.notify();
        Some(id)
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let mut finished_any = false;
        for entry in self
            .entries
            .iter_mut()
            .filter(|entry| entry.download.active())
        {
            if let Some(download) = entry.source.snapshot() {
                let was_active = entry.download.active();
                entry.download = entry.meter.measure(download, now);
                if was_active && !entry.download.active() {
                    finished_any = true;
                }
            }
        }
        if finished_any {
            self.persist();
        }
        cx.notify();
    }

    pub(super) fn files(&self) -> impl Iterator<Item = &Download> {
        self.entries.iter().map(|entry| &entry.download)
    }

    pub fn shelf(&self, query: &str) -> Vec<(DownloadId, Download)> {
        shelf(&self.entries, query)
            .into_iter()
            .map(|entry| (entry.id, entry.download.clone()))
            .collect()
    }

    pub fn payload(&self) -> Value {
        downloads_payload(&self.entries)
    }

    pub fn find(&self, path: &Path) -> Option<DownloadId> {
        self.entries
            .iter()
            .find(|entry| entry.download.path == path)
            .map(|entry| entry.id)
    }

    fn entry(&self, id: DownloadId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn download(&self, id: DownloadId) -> Option<&Download> {
        self.entry(id).map(|entry| &entry.download)
    }

    pub fn control(&self, id: DownloadId, control: Control) {
        if let Some(entry) = self.entry(id) {
            entry.source.control(control);
        }
    }

    pub fn remove(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        self.entries.retain(|entry| entry.id != id);
        self.persist();
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.entries.retain(|entry| entry.download.active());
        self.persist();
        cx.notify();
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn active(&self) -> bool {
        self.entries.iter().any(|entry| entry.download.active())
    }

    pub fn finished(&self) -> bool {
        self.entries.iter().any(|entry| !entry.download.active())
    }
}

pub fn progress_bar(fraction: f32, colors: &Colors) -> impl IntoElement {
    div()
        .h(px(PROGRESS_HEIGHT_PX))
        .w_full()
        .rounded_full()
        .bg(rgba(colors.overlay))
        .child(
            div()
                .h_full()
                .w(relative(fraction))
                .rounded_full()
                .bg(rgba(colors.muted)),
        )
}

impl Browser {
    pub(super) fn downloads_button(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let downloads = self.downloads.read(cx);
        if downloads.is_empty() {
            return None;
        }
        let ink = self.colors().text;
        let button = icon_button("downloads", Icon::Download, self.colors())
            .when(downloads.active(), |button| button.bg(tint(ink, 0x2e)))
            .on_click(cx.listener(|browser, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                browser.toggle_downloads(window, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(Target::Downloads, cx),
            );
        Some(button)
    }
}
