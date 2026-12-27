use std::time::{Duration, Instant};

use gpui::{
    AnyElement, ClickEvent, Context, Div, FontWeight, MouseButton, MouseDownEvent, Stateful, Task,
    Window, div, prelude::*, px, rgba,
};

use super::{
    browser::Browser,
    downloads::{Control, DownloadId, open_file, progress_bar, show_in_folder},
    icon::Icon,
    surface::{CONTROL_CORNER_PX, PANEL_CORNER_PX, surface, text_button, tint},
    toolbar::icon_button,
};
use crate::{
    config::blueprint::Draft,
    download::{Download, State},
    internal::Page,
    locale::Text,
    storage::archive::Batch,
};

pub const DOWNLOAD_LINGER: Duration = Duration::from_secs(6);
pub const NOTICE_LINGER: Duration = Duration::from_millis(2400);
pub const ACTION_LINGER: Duration = Duration::from_secs(6);

const WIDTH_PX: f32 = 360.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Download(DownloadId),
    Notice(String),
    UndoCustomization(Box<Draft>),
    UndoArchive { message: String, batch: Batch },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastState {
    kind: ToastKind,
    expires_at: Option<Instant>,
}

pub struct Toast {
    state: ToastState,
    lingering: Option<Task<()>>,
}

#[derive(Clone, Copy)]
enum Action {
    AllDownloads,
    Cancel,
    ShowInFolder,
    Open,
}

impl ToastKind {
    pub fn linger(&self) -> Duration {
        match self {
            Self::Download(_) => DOWNLOAD_LINGER,
            Self::Notice(_) => NOTICE_LINGER,
            Self::UndoArchive { .. } | Self::UndoCustomization(_) => ACTION_LINGER,
        }
    }

    pub fn auto_dismisses_immediately(&self) -> bool {
        !matches!(self, Self::Download(_))
    }
}

impl ToastState {
    pub fn new(kind: ToastKind, now: Instant) -> Self {
        let expires_at = kind
            .auto_dismisses_immediately()
            .then(|| now + kind.linger());
        Self { kind, expires_at }
    }

    pub fn kind(&self) -> &ToastKind {
        &self.kind
    }

    pub fn expires_at(&self) -> Option<Instant> {
        self.expires_at
    }

    pub fn settle(&mut self, now: Instant) -> Option<Duration> {
        if self.expires_at.is_some() {
            return None;
        }
        let linger = self.kind.linger();
        self.expires_at = Some(now + linger);
        Some(linger)
    }

    pub fn is_expired(&self, now: Instant) -> bool {
        self.expires_at.is_some_and(|deadline| now >= deadline)
    }

    pub fn take_undo_batch(self) -> Option<Batch> {
        match self.kind {
            ToastKind::UndoArchive { batch, .. } => Some(batch),
            _ => None,
        }
    }
}

impl Action {
    fn look(self) -> (&'static str, Text) {
        match self {
            Action::AllDownloads => ("download-toast-all", Text::AllDownloads),
            Action::Cancel => ("download-toast-cancel", Text::Cancel),
            Action::ShowInFolder => ("download-toast-folder", Text::ShowInFolder),
            Action::Open => ("download-toast-open", Text::OpenFile),
        }
    }
}

fn actions(state: State) -> &'static [Action] {
    match state {
        State::InProgress | State::Paused => &[Action::AllDownloads, Action::Cancel],
        State::Completed => &[Action::AllDownloads, Action::ShowInFolder, Action::Open],
        State::Interrupted | State::Cancelled => &[Action::AllDownloads],
    }
}

impl Browser {
    fn spawn_toast_dismiss(
        &self,
        linger: Duration,
        dismiss: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |browser, cx| {
            cx.background_executor().timer(linger).await;
            browser.update(cx, dismiss).ok();
        })
    }

    fn show_transient_toast(&mut self, kind: ToastKind, cx: &mut Context<Self>) {
        let state = ToastState::new(kind, Instant::now());
        let linger = state.kind().linger();
        let lingering = self.spawn_toast_dismiss(linger, Self::dismiss_status_toast, cx);
        self.status_toast = Some(Toast {
            state,
            lingering: Some(lingering),
        });
        cx.notify();
    }

    pub(super) fn announce(&mut self, id: Option<DownloadId>, cx: &mut Context<Self>) {
        let Some(id) = id else {
            return;
        };
        self.toast = Some(Toast {
            state: ToastState::new(ToastKind::Download(id), Instant::now()),
            lingering: None,
        });
        cx.notify();
    }

    pub(super) fn show_notice(&mut self, message: String, cx: &mut Context<Self>) {
        self.show_transient_toast(ToastKind::Notice(message), cx);
    }

    pub(super) fn show_undo_archive(
        &mut self,
        message: String,
        batch: Batch,
        cx: &mut Context<Self>,
    ) {
        self.show_transient_toast(ToastKind::UndoArchive { message, batch }, cx);
    }

    pub(super) fn settle_toast(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self
            .toast
            .as_ref()
            .and_then(|toast| match toast.state.kind() {
                ToastKind::Download(id) if toast.lingering.is_none() => Some(*id),
                _ => None,
            })
        else {
            return;
        };
        if self
            .downloads
            .read(cx)
            .download(id)
            .is_some_and(Download::active)
        {
            return;
        }
        let Some(toast) = self.toast.as_mut() else {
            return;
        };
        let Some(linger) = toast.state.settle(Instant::now()) else {
            return;
        };
        let lingering = self.spawn_toast_dismiss(linger, Self::dismiss_toast, cx);
        if let Some(toast) = self.toast.as_mut() {
            toast.lingering = Some(lingering);
        }
    }

    pub(super) fn dismiss_toast(&mut self, cx: &mut Context<Self>) {
        if self.toast.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn dismiss_status_toast(&mut self, cx: &mut Context<Self>) {
        if self.status_toast.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn click_away_from_toast(
        &mut self,
        _: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_toast(cx);
        self.dismiss_status_toast(cx);
    }

    pub(super) fn show_undo_customization(&mut self, previous: Draft, cx: &mut Context<Self>) {
        self.show_transient_toast(ToastKind::UndoCustomization(Box::new(previous)), cx);
    }

    fn undo_status(&mut self, cx: &mut Context<Self>) {
        let Some(toast) = self.status_toast.take() else {
            return;
        };
        match toast.state.kind {
            ToastKind::UndoCustomization(previous) => {
                self.change_settings(|settings| previous.apply(settings), cx)
            }
            ToastKind::UndoArchive { batch, .. } => self.undo_archive(batch, cx),
            _ => {}
        }
    }

    fn act_on_toast(&mut self, id: DownloadId, action: Action, cx: &mut Context<Self>) {
        let downloads = self.downloads.read(cx);
        let Some(path) = downloads.download(id).map(|download| download.path.clone()) else {
            return;
        };
        match action {
            Action::Cancel => return downloads.control(id, Control::Cancel),
            Action::AllDownloads => self.show_page(Page::Downloads, cx),
            Action::ShowInFolder => show_in_folder(&path),
            Action::Open => open_file(&path),
        }
        self.dismiss_toast(cx);
    }

    fn toast_button(
        &self,
        id: DownloadId,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (name, label) = action.look();
        text_button(name, self.text(label), self.colors()).on_click(
            cx.listener(move |browser, _: &ClickEvent, _, cx| browser.act_on_toast(id, action, cx)),
        )
    }

    fn toast_heading(&self, download: &Download, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(Icon::Download.tinted(rgba(colors.muted)))
            .child(div().flex_1().min_w_0().truncate().child(download.name()))
            .child(
                icon_button("download-toast-close", Icon::X, colors).on_click(
                    cx.listener(|browser, _: &ClickEvent, _, cx| browser.dismiss_toast(cx)),
                ),
            )
    }

    pub(super) fn download_toast(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let ToastKind::Download(id) = self.toast.as_ref()?.state.kind() else {
            return None;
        };
        let id = *id;
        let download = self.downloads.read(cx).download(id)?.clone();
        let colors = self.colors();
        let progress = download.progress().filter(|_| download.active());
        let buttons = actions(download.state)
            .iter()
            .map(|action| self.toast_button(id, *action, cx))
            .collect::<Vec<_>>();
        let card = surface(colors)
            .w(px(WIDTH_PX))
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .rounded(px(PANEL_CORNER_PX))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.toast_heading(&download, cx))
            .children(progress.map(|fraction| progress_bar(fraction, colors)))
            .child(
                div()
                    .text_xs()
                    .text_color(rgba(colors.muted))
                    .child(download.status()),
            )
            .child(div().flex().justify_end().gap_2().children(buttons));
        Some(self.cutouts.see_through(PANEL_CORNER_PX).child(card))
    }

    fn pill_toast(
        &self,
        icon: Icon,
        message: &str,
        action: Option<AnyElement>,
    ) -> impl IntoElement {
        let colors = self.colors();
        let pill = div()
            .px_3p5()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(colors.text))
            .text_color(rgba(colors.on_text))
            .text_xs()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(icon.tinted(rgba(colors.on_text)))
            .child(message.to_owned())
            .children(action);
        self.cutouts.see_through(CONTROL_CORNER_PX).child(pill)
    }

    pub(super) fn status_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let kind = self.status_toast.as_ref()?.state.kind();
        match kind {
            ToastKind::Download(_) => None,
            ToastKind::Notice(message) => Some(
                self.pill_toast(Icon::Check, message, None)
                    .into_any_element(),
            ),
            ToastKind::UndoArchive { .. } | ToastKind::UndoCustomization(_) => {
                let (icon, message) = match kind {
                    ToastKind::UndoArchive { message, .. } => (Icon::Archive, message.as_str()),
                    _ => (Icon::Check, "Customization applied"),
                };
                let on_text = self.colors().on_text;
                let undo = div()
                    .id("toast-undo")
                    .px_2()
                    .py_0p5()
                    .ml_1()
                    .rounded(px(CONTROL_CORNER_PX))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .hover(move |button| button.bg(tint(on_text, 0x26)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|browser, _: &ClickEvent, _, cx| browser.undo_status(cx)))
                    .child(self.text(Text::Undo))
                    .into_any_element();
                Some(
                    self.pill_toast(icon, message, Some(undo))
                        .into_any_element(),
                )
            }
        }
    }
}
