mod audio;
pub mod autofill;
mod backdrop;
mod background;
mod context_menu;
mod cosmetic;
mod crash;
mod cutout;
mod darkmode;
mod devtools;
mod download;
mod filter;
mod find;
mod focus;
mod fullscreen;
mod input;
mod key;
mod link;
pub mod media;
mod memory;
mod native;
mod navigation;
mod permission;
mod preload;
mod profile;
mod reader;
pub mod revival;
pub mod runtime;
mod scheme;
pub mod script;
mod scrollbar;
mod signal;
pub mod sleep;
mod snapshot;
mod sponsorblock;
mod token;
pub mod volume;
mod youtube;
mod zoom;

use std::{
    cell::Cell,
    collections::BTreeSet,
    future::Future,
    mem,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use futures::{StreamExt, channel::mpsc::UnboundedReceiver};
use gpui::{
    Bounds, ClipboardItem, Context, Entity, EventEmitter, Pixels, SharedString, Task, canvas,
    prelude::*, px,
};
use url::Url;
use windows::{Win32::Foundation::RECT, core::Result};

pub use audio::Audio;
pub use cutout::Cutouts;
pub use download::Transfer;
pub use memory::{FrameId, Memory};
pub use permission::Access;
pub use permission::Prompt as PermissionPrompt;
pub use profile::default_downloads;
pub use runtime::{Environment, Escape, Runtime, Setup, window_handle};
pub use snapshot::{HEIGHT_PX as SNAPSHOT_HEIGHT_PX, WIDTH_PX as SNAPSHOT_WIDTH_PX};
pub use volume::{DEFAULT_PERCENT as DEFAULT_VOLUME_PERCENT, Volume};

use crate::{
    backdrop::{Backdrop, Surfaces},
    find::Matches,
    internal::{self, Page},
    reader::Config as ReaderStyle,
    storage::{
        permissions::{Kind, Origin, State},
        profile::ProfileId,
    },
    zoom::{Step, Zoom},
};
use autofill::{Fill, Login, Submission};
use background::BackgroundPlay;
use crash::Failure;
use darkmode::DarkMode;
use download::Prompt;
use filter::Filter;
use focus::Focus;
use magpie_engine::{
    blocker::{site, web_site},
    sponsorblock::{Request, VideoId},
};
use media::{Control, Track};
use native::{Native, Placement, Rounded, report};
use preload::Preloading;
use revival::{Revival, Revive};
use runtime::{Created, Generation};
use scrollbar::Scrollbars;
use signal::{CurrentPage, History, Signal, Signals};
use sleep::Activity;
use token::Token;
use volume::VolumeControl;

const PAINT_SETTLE: Duration = Duration::from_millis(1500);
const NEW_TAB_TITLE: &str = "New Tab";
const MAX_QUEUED_POPUPS: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit {
    pub url: Url,
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    Foreground,
    Background,
    Split,
}

pub struct Opening {
    pub profile: ProfileId,
    pub url: Option<Url>,
    pub surfaces: Surfaces,
    pub volume: Volume,
}

pub enum Event {
    Visited(Visit),
    Updated(Visit),
    Opened(Url, Disposition),
    Favicon { page: Url, png: Vec<u8> },
    Snapshot { page: Url, jpeg: Vec<u8> },
    Focused,
    Download(Transfer),
    DownloadVideo(Url),
    Zoomed,
    Fullscreen(bool),
    Internal(internal::Message),
    ReaderStyle(ReaderStyle),
    Submitted(Submission),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Visibility {
    #[default]
    Hidden,
    Shown,
    Focused,
}

#[derive(Default)]
struct PageScripts {
    scrollbars: Scrollbars,
    dark_mode: DarkMode,
    focus: Focus,
    preloading: Preloading,
    background_play: BackgroundPlay,
    volume: VolumeControl,
}

pub struct WebView {
    runtime: Rc<Runtime>,
    profile: ProfileId,
    native: Option<Native>,
    url: Option<Url>,
    title: String,
    history: History,
    loading: bool,
    surfaces: Surfaces,
    matches: Option<Matches>,
    placement: Option<Placement>,
    visibility: Visibility,
    revealed: Visibility,
    shown_or_hidden: Instant,
    audio: Audio,
    volume: Volume,
    track: Option<Track>,
    asleep: bool,
    settling: Task<()>,
    creating: Task<()>,
    generation: Generation,
    scripts: PageScripts,
    crashed: bool,
    revival: Revival,
    prompts: Vec<PermissionPrompt>,
    asked: BTreeSet<Kind>,
    login: Login,
    blocked: Rc<Cell<usize>>,
    pump: Task<()>,
}

struct Prepared {
    native: Native,
    generation: Generation,
    signals: UnboundedReceiver<Signal>,
}

fn frame(bounds: Bounds<Pixels>, scale: f32, corner_px: f32) -> Rounded {
    let physical = |logical: Pixels| cutout::physical(logical, scale);
    Rounded {
        x: physical(bounds.origin.x),
        y: physical(bounds.origin.y),
        width: physical(bounds.size.width),
        height: physical(bounds.size.height),
        corner: physical(px(2.0 * corner_px)),
    }
}

fn visible(bounds: Bounds<Pixels>, mask: Bounds<Pixels>, scale: f32) -> RECT {
    let physical = |logical: Pixels| cutout::physical(logical, scale);
    let shown = bounds.intersect(&mask);
    let start = shown.origin - bounds.origin;
    RECT {
        left: physical(start.x),
        top: physical(start.y),
        right: physical(start.x + shown.size.width),
        bottom: physical(start.y + shown.size.height),
    }
}

fn replace<T: PartialEq>(slot: &mut T, value: T) -> bool {
    if *slot == value {
        return false;
    }
    *slot = value;
    true
}

fn wire(
    created: &Created,
    runtime: &Rc<Runtime>,
    signals: &Signals,
    blocked: Rc<Cell<usize>>,
) -> Result<()> {
    let Created {
        native,
        environment,
        ..
    } = created;
    let page = CurrentPage::default();
    let token = Token::new();
    navigation::wire(native, Rc::clone(runtime), Rc::clone(&page), signals)?;
    input::wire(&native.controller, Rc::clone(runtime), signals)?;
    audio::wire(&native.webview, signals)?;
    darkmode::wire(&native.webview, signals.clone())?;
    link::wire(native, token.clone(), signals.clone())?;
    context_menu::wire(native, environment, Rc::clone(runtime), signals.clone())?;
    devtools::wire(&native.webview)?;
    zoom::wire(native, token.clone(), signals)?;
    find::wire(&native.webview, signals)?;
    media::wire(native, token.clone(), signals.clone())?;
    fullscreen::wire(&native.webview, signals.clone())?;
    crash::wire(&native.webview, signals.clone())?;
    permission::wire(&native.webview, Rc::clone(runtime), signals.clone())?;
    scheme::wire(&native.webview, signals.clone())?;
    download::wire(&native.webview, Rc::clone(runtime), signals.clone())?;
    cosmetic::wire(native, Arc::clone(runtime.shield()), Rc::clone(&page))?;
    sponsorblock::wire(native, token.clone(), signals.clone())?;
    reader::wire(native, token.clone(), signals.clone())?;
    autofill::wire(native, token, signals.clone())?;
    youtube::wire(native, Rc::clone(runtime))?;
    filter::wire(
        &native.webview,
        Filter {
            environment: environment.clone(),
            runtime: Rc::clone(runtime),
            page,
            blocked,
        },
    )
}

impl PageScripts {
    fn apply(&mut self, native: &Native, runtime: &Runtime) {
        report(self.scrollbars.apply(native, runtime.classic_scrollbars()));
        report(self.dark_mode.apply(native, &runtime.dark_mode()));
        report(self.focus.apply(native, &runtime.focus()));
        report(
            self.preloading
                .apply(native, runtime.privacy().block_preloading),
        );
        report(
            self.background_play
                .apply(native, runtime.background_play()),
        );
    }
}

fn release_focus(native: &Native, runtime: &Runtime) {
    if native.focused() {
        runtime.focus_shell();
    }
}

fn reveal(native: &Native, runtime: &Runtime, visibility: Visibility) {
    match visibility {
        Visibility::Hidden => {
            release_focus(native, runtime);
            native.hide();
        }
        Visibility::Shown => {
            release_focus(native, runtime);
            native.show();
        }
        Visibility::Focused => {
            native.show();
            native.focus();
        }
    }
}

fn access(state: State) -> Option<Access> {
    match state {
        State::Ask => None,
        State::Allow => Some(Access::Granted),
        State::Block => Some(Access::Denied),
    }
}

fn ask_where_to_save(prompt: Prompt, cx: &mut Context<WebView>) {
    let suggested = prompt.suggested();
    let folder = suggested.parent().unwrap_or(&suggested);
    let name = suggested.file_name().and_then(|name| name.to_str());
    let chosen = cx.prompt_for_new_path(folder, name);
    cx.spawn(async move |view, cx| {
        let path = chosen.await.ok().and_then(|picked| picked.ok()).flatten();
        if let Some(transfer) = prompt.finish(path) {
            view.update(cx, |_, cx| cx.emit(Event::Download(transfer)))
                .ok();
        }
    })
    .detach();
}

impl WebView {
    pub fn new(runtime: Rc<Runtime>, opening: Opening, cx: &mut Context<Self>) -> Self {
        let Opening {
            profile,
            url,
            surfaces,
            volume,
        } = opening;
        let mut view = Self {
            runtime,
            profile,
            native: None,
            url,
            title: String::new(),
            history: History::default(),
            loading: false,
            surfaces,
            matches: None,
            placement: None,
            visibility: Visibility::Hidden,
            revealed: Visibility::Hidden,
            shown_or_hidden: Instant::now(),
            audio: Audio {
                playing: false,
                muted: volume.is_muted(),
            },
            volume,
            track: None,
            asleep: false,
            settling: Task::ready(()),
            creating: Task::ready(()),
            generation: Generation::default(),
            scripts: PageScripts::default(),
            crashed: false,
            revival: Revival::default(),
            prompts: Vec::new(),
            asked: BTreeSet::new(),
            login: Login::default(),
            blocked: Rc::new(Cell::new(0)),
            pump: Task::ready(()),
        };
        view.create(cx);
        view
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        let runtime = Rc::clone(&self.runtime);
        let profile = self.profile.clone();
        self.creating = cx.spawn(async move |view, cx| {
            let created = runtime.native(&profile).await;
            let prepared = view.update(cx, |view, cx| view.prepare(created, cx));
            let Ok(Some(prepared)) = prepared else {
                return;
            };
            prepared.native.registrations.settled().await;
            view.update(cx, |view, cx| view.attach(prepared, cx)).ok();
        });
    }

    fn prepare(&mut self, created: Result<Created>, cx: &mut Context<Self>) -> Option<Prepared> {
        match created.and_then(|created| self.connect(created)) {
            Ok(prepared) => Some(prepared),
            Err(error) => {
                eprintln!("magpie: could not create a WebView2: {error}");
                self.end(cx);
                cx.notify();
                None
            }
        }
    }

    fn connect(&mut self, created: Created) -> Result<Prepared> {
        let (signals, receiver) = signal::channel();
        wire(&created, &self.runtime, &signals, Rc::clone(&self.blocked))?;
        let Created {
            native, generation, ..
        } = created;
        self.scripts = PageScripts::default();
        self.scripts.apply(&native, &self.runtime);
        report(self.scripts.volume.apply(&native, self.volume));
        Ok(Prepared {
            native,
            generation,
            signals: receiver,
        })
    }

    pub fn url(&self) -> Option<&Url> {
        self.url.as_ref()
    }

    pub fn profile(&self) -> &ProfileId {
        &self.profile
    }

    pub fn title(&self) -> SharedString {
        let host = || self.url.as_ref().and_then(site);
        match self.title.is_empty() {
            false => self.title.clone().into(),
            true => host().unwrap_or_else(|| NEW_TAB_TITLE.to_owned()).into(),
        }
    }

    pub fn loading(&self) -> bool {
        self.loading
    }

    pub fn blocked_count(&self) -> usize {
        self.blocked.get()
    }

    pub fn can_go_back(&self) -> bool {
        self.history.back
    }

    pub fn can_go_forward(&self) -> bool {
        self.history.forward
    }

    pub fn open(&mut self, url: Url, cx: &mut Context<Self>) {
        match &self.native {
            Some(native) => native.navigate(&url),
            None => {
                self.url = Some(url);
                self.recreate_if_crashed(cx);
            }
        }
        cx.notify();
    }

    pub fn back(&mut self, _: &mut Context<Self>) {
        self.native.iter().for_each(Native::back);
    }

    pub fn forward(&mut self, _: &mut Context<Self>) {
        self.native.iter().for_each(Native::forward);
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        match &self.native {
            Some(native) => native.reload(),
            None => self.recreate_if_crashed(cx),
        }
    }

    pub fn hard_reload(&mut self, cx: &mut Context<Self>) {
        let Some(native) = &self.native else {
            return self.recreate_if_crashed(cx);
        };
        let reloading = native.reload_bypassing_cache();
        cx.spawn(async move |_, _| report(reloading.await)).detach();
    }

    fn recreate_if_crashed(&mut self, cx: &mut Context<Self>) {
        if self.crashed {
            self.create(cx);
        }
    }

    pub fn print(&mut self, _: &mut Context<Self>) {
        self.native.iter().for_each(Native::print);
    }

    pub fn save_page(&mut self, _: &mut Context<Self>) {
        self.native.iter().for_each(Native::save_page);
    }

    pub fn open_dev_tools(&mut self, _: &mut Context<Self>) {
        self.native.iter().for_each(Native::open_dev_tools);
    }

    pub fn toggle_reader(&mut self, _: &mut Context<Self>) {
        let Some(native) = &self.native else {
            return;
        };
        if self.url.as_ref().and_then(web_site).is_none() {
            return;
        }
        reader::toggle(
            native,
            &self.runtime.reader(),
            self.runtime.language().locale(),
        );
    }

    pub fn audio(&self) -> Audio {
        self.audio
    }

    pub fn volume(&self) -> Volume {
        self.volume
    }

    pub fn set_volume(&mut self, percent: u8, cx: &mut Context<Self>) {
        self.volume.set(percent);
        self.audio.muted = self.volume.is_muted();
        if let Some(native) = &self.native {
            report(self.scripts.volume.apply(native, self.volume));
        }
        cx.notify();
    }

    pub fn track(&self) -> Option<&Track> {
        self.track.as_ref()
    }

    pub fn control(&self, control: Control) {
        if let Some(native) = &self.native {
            media::control(&native.webview, control);
        }
    }

    pub fn seek(&self, position: f64) {
        if let Some(native) = &self.native {
            media::seek(&native.webview, position);
        }
    }

    pub fn asleep(&self) -> bool {
        self.asleep
    }

    pub fn mute(&mut self, cx: &mut Context<Self>) {
        self.volume.mute();
        self.audio.muted = true;
        if let Some(native) = &self.native {
            report(self.scripts.volume.apply(native, self.volume));
        }
        cx.notify();
    }

    pub fn unmute(&mut self, cx: &mut Context<Self>) {
        self.volume.unmute();
        self.audio.muted = false;
        if let Some(native) = &self.native {
            report(self.scripts.volume.apply(native, self.volume));
        }
        cx.notify();
    }

    pub fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        match self.volume.is_muted() {
            true => self.unmute(cx),
            false => self.mute(cx),
        }
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        self.native.iter().for_each(Native::stop);
        self.loading = false;
        cx.notify();
    }

    pub fn matches(&self) -> Option<Matches> {
        self.matches
    }

    pub fn find(&mut self, query: &str, cx: &mut Context<Self>) {
        if query.is_empty() {
            return self.stop_find(cx);
        }
        if let Some(native) = &self.native {
            native.find(query);
        }
    }

    pub fn find_next(&mut self, _: &mut Context<Self>) {
        self.native.iter().for_each(Native::find_next);
    }

    pub fn find_previous(&mut self, _: &mut Context<Self>) {
        self.native.iter().for_each(Native::find_previous);
    }

    pub fn stop_find(&mut self, cx: &mut Context<Self>) {
        self.native.iter().for_each(Native::stop_find);
        self.matches = None;
        cx.notify();
    }

    pub fn zoom(&self) -> Zoom {
        self.url
            .as_ref()
            .map_or_else(|| self.runtime.default_zoom(), |url| self.runtime.zoom(url))
    }

    pub fn zoomed(&self) -> bool {
        self.zoom() != self.runtime.default_zoom()
    }

    pub fn step_zoom(&mut self, step: Step, cx: &mut Context<Self>) {
        let Some(url) = &self.url else {
            return;
        };
        let zoom = self.zoom().step(step, self.runtime.default_zoom());
        self.runtime.set_zoom(url, zoom);
        self.apply_zoom();
        cx.emit(Event::Zoomed);
        cx.notify();
    }

    pub fn apply_zoom(&self) {
        if let Some(native) = &self.native {
            native.zoom_to(self.zoom().factor());
        }
    }

    pub fn apply_settings(&mut self) {
        self.apply_zoom();
        if let Some(native) = &self.native {
            self.scripts.apply(native, &self.runtime);
        }
    }

    pub fn set_surfaces(&mut self, surfaces: Surfaces) {
        self.surfaces = surfaces;
        self.paint(self.backdrop(self.url.as_ref()));
    }

    fn backdrop(&self, page: Option<&Url>) -> Backdrop {
        page.map_or(self.surfaces.theme, |page| {
            self.runtime.backdrop(page, self.surfaces)
        })
    }

    fn paint(&self, backdrop: Backdrop) {
        if let Some(native) = &self.native {
            native.paint(backdrop);
        }
    }

    fn remember_backdrop(&self, page: &Url, measured: Backdrop) {
        self.runtime.remember_backdrop(page, measured);
        if self.url.as_ref() == Some(page) {
            self.paint(self.backdrop(Some(page)));
        }
    }

    pub fn login_field(&self) -> Option<autofill::Field> {
        self.login.field(self.zoom().factor() as f32)
    }

    pub fn forget_login_field(&mut self, cx: &mut Context<Self>) {
        if self.login.focused() {
            self.login.see(autofill::Sighting::Left);
            cx.notify();
        }
    }

    pub fn autofill(&mut self, fill: &Fill, cx: &mut Context<Self>) {
        if let (Some(native), Some(page)) = (&self.native, &self.url) {
            autofill::fill(&native.webview, page, fill);
            self.login.filled();
            cx.notify();
        }
    }

    pub fn exit_fullscreen(&self) {
        if let Some(native) = &self.native {
            fullscreen::exit(&native.webview);
        }
    }

    pub fn blur(&self) {
        if let Some(native) = &self.native {
            release_focus(native, &self.runtime);
        }
    }

    pub fn frame(&self) -> Option<FrameId> {
        memory::main_frame(&self.native.as_ref()?.webview)
    }

    pub fn capture(&mut self, cx: &mut Context<Self>) {
        let Some(native) = self
            .native
            .as_ref()
            .filter(|_| self.visibility != Visibility::Hidden)
        else {
            return;
        };
        let Some(page) = self.url.clone() else {
            return;
        };
        let captured = snapshot::capture(&native.webview);
        cx.spawn(async move |view, cx| {
            let page_jpeg = match captured.await {
                Ok(jpeg) => jpeg,
                Err(error) => {
                    return eprintln!("magpie: could not capture a page preview: {error}");
                }
            };
            match cx
                .background_spawn(async move { snapshot::shrink(&page_jpeg) })
                .await
            {
                Ok(Some(jpeg)) => view
                    .update(cx, |view, cx| view.keep(page, jpeg, cx))
                    .unwrap_or_default(),
                Ok(None) => {}
                Err(error) => eprintln!("magpie: could not shrink a page preview: {error}"),
            }
        })
        .detach();
    }

    fn keep(&self, page: Url, jpeg: Vec<u8>, cx: &mut Context<Self>) {
        if self.url.as_ref() == Some(&page) {
            cx.emit(Event::Snapshot { page, jpeg });
        }
    }

    fn capture_once_painted(&mut self, cx: &mut Context<Self>) {
        self.settling = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(PAINT_SETTLE).await;
            view.update(cx, Self::capture).ok();
        });
    }

    pub fn show(&mut self, visibility: Visibility, cx: &mut Context<Self>) {
        if self.visibility == visibility {
            return;
        }
        match visibility {
            Visibility::Hidden => self.capture(cx),
            Visibility::Shown | Visibility::Focused => self.capture_once_painted(cx),
        }
        self.visibility = visibility;
        self.shown_or_hidden = Instant::now();
        if visibility != Visibility::Hidden && self.crashed {
            self.reload(cx);
        }
        let Some(native) = &self.native else {
            return;
        };
        if visibility != Visibility::Hidden && mem::take(&mut self.asleep) {
            native.resume();
        }
        if visibility == Visibility::Hidden {
            self.present();
        }
    }

    fn presented(&self) -> Visibility {
        match (self.crashed, &self.placement) {
            (false, Some(_)) => self.visibility,
            (true, _) | (_, None) => Visibility::Hidden,
        }
    }

    fn crash(&mut self, failure: Failure, cx: &mut Context<Self>) {
        match failure {
            Failure::Page => {}
            Failure::Browser => self.lose_browser(),
        }
        self.end(cx);
    }

    fn end(&mut self, cx: &mut Context<Self>) {
        self.crashed = true;
        self.loading = false;
        self.forget_page_state(cx);
        self.present();
        match self.revival.ended(Instant::now(), self.visibility) {
            Revive::Now => self.reload(cx),
            Revive::WhenShown => {}
        }
    }

    fn lose_browser(&mut self) {
        self.runtime.restart(self.generation);
        self.native = None;
    }

    fn revive(&mut self) {
        if mem::take(&mut self.crashed) {
            self.present();
        }
    }

    fn present(&mut self) {
        let presented = self.presented();
        let Some(native) = &self.native else {
            return;
        };
        if replace(&mut self.revealed, presented) {
            reveal(native, &self.runtime, presented);
        }
    }

    fn activity(&self) -> Activity {
        Activity {
            visibility: self.visibility,
            audio: self.audio,
            unchanged_for: self.shown_or_hidden.elapsed(),
        }
    }

    pub fn rest(&mut self, idle: Duration, cx: &mut Context<Self>) {
        let Some(native) = self.native.as_ref().filter(|_| !self.asleep) else {
            return;
        };
        if !self.activity().drowsy(idle) {
            return;
        }
        let suspended = native.suspend();
        cx.spawn(async move |view, cx| match suspended.await {
            Ok(true) => view.update(cx, Self::fall_asleep).unwrap_or_default(),
            Ok(false) => {}
            Err(error) => eprintln!("magpie: could not suspend a WebView2: {error}"),
        })
        .detach();
    }

    fn fall_asleep(&mut self, cx: &mut Context<Self>) {
        if self.visibility == Visibility::Hidden {
            self.asleep = true;
            cx.notify();
        }
    }

    fn place(&mut self, placement: Placement) {
        let moved = self.placement.as_ref() != Some(&placement);
        if let Some(native) = self.native.as_ref().filter(|_| moved) {
            native.place(&placement);
        }
        self.placement = Some(placement);
        self.present();
    }

    fn attach(&mut self, prepared: Prepared, cx: &mut Context<Self>) {
        let Prepared {
            native,
            generation,
            signals: mut receiver,
        } = prepared;
        native.paint(self.backdrop(self.url.as_ref()));
        if let Some(placement) = &self.placement {
            native.place(placement);
        }
        if let Some(url) = &self.url {
            native.navigate(url);
        }
        self.native = Some(native);
        self.generation = generation;
        self.crashed = false;
        self.revealed = Visibility::Hidden;
        self.present();
        self.pump = cx.spawn(async move |view, cx| {
            while let Some(signal) = receiver.next().await {
                let received = view.update(cx, |view, cx| {
                    if view.receive(signal, cx) {
                        cx.notify();
                    }
                });
                if received.is_err() {
                    return;
                }
            }
        });
    }

    fn visit(&self) -> Option<Visit> {
        Some(Visit {
            url: self.url.clone()?,
            title: self.title().to_string(),
        })
    }

    fn forget_page_state(&mut self, cx: &mut Context<Self>) {
        self.matches = None;
        self.settle_where(|_| Some(Access::Denied), cx);
    }

    fn start_loading(&mut self, page: &Url, cx: &mut Context<Self>) {
        self.paint(self.backdrop(Some(page)));
        self.revive();
        self.loading = true;
        self.blocked.set(0);
        self.track = None;
        self.login = Login::default();
        self.forget_page_state(cx);
    }

    fn follow_source(&mut self, url: Url, cx: &mut Context<Self>) {
        self.leave_origin(&url);
        self.url = Some(url);
        self.emit_visit(Event::Updated, cx);
    }

    fn retitle(&mut self, title: String, cx: &mut Context<Self>) -> bool {
        if !replace(&mut self.title, title) {
            return false;
        }
        self.emit_visit(Event::Updated, cx);
        true
    }

    fn finish_loading(&mut self, cx: &mut Context<Self>) {
        self.loading = false;
        self.capture_once_painted(cx);
        self.emit_visit(Event::Visited, cx);
    }

    fn emit_favicon(&self, png: Vec<u8>, cx: &mut Context<Self>) {
        if let Some(page) = self.url.clone() {
            cx.emit(Event::Favicon { page, png });
        }
    }

    fn receive(&mut self, signal: Signal, cx: &mut Context<Self>) -> bool {
        match signal {
            Signal::Matches(matches) => replace(&mut self.matches, Some(matches)),
            Signal::History(history) => replace(&mut self.history, history),
            Signal::Audio(audio) => {
                self.volume.sync_native_muted(audio.muted);
                replace(&mut self.audio, audio)
            }
            Signal::Track(track) => replace(&mut self.track, Some(track)),
            Signal::Title(title) => self.retitle(title, cx),
            Signal::Started(page) => {
                self.start_loading(&page, cx);
                true
            }
            Signal::Cancelled => replace(&mut self.loading, false),
            Signal::Source(url) => {
                self.follow_source(url, cx);
                true
            }
            Signal::Finished => {
                self.finish_loading(cx);
                true
            }
            Signal::Permission(prompt) => {
                self.ask(prompt);
                true
            }
            Signal::Login(sighting) => {
                self.login.see(sighting);
                true
            }
            Signal::Crashed(failure) => {
                self.crash(failure, cx);
                true
            }
            relayed => {
                self.relay(relayed, cx);
                false
            }
        }
    }

    fn relay(&mut self, signal: Signal, cx: &mut Context<Self>) {
        match signal {
            Signal::Backdrop { page, backdrop } => self.remember_backdrop(&page, backdrop),
            Signal::Rewritten(url) => self.open(url, cx),
            Signal::Prompt(prompt) => ask_where_to_save(prompt, cx),
            Signal::Download(transfer) => cx.emit(Event::Download(transfer)),
            Signal::Zoom(step) => self.step_zoom(step, cx),
            Signal::ZoomDrifted => self.apply_zoom(),
            Signal::Favicon(png) => self.emit_favicon(png, cx),
            Signal::Opened(url, disposition) => cx.emit(Event::Opened(url, disposition)),
            Signal::Copied(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            Signal::DownloadVideo(url) => cx.emit(Event::DownloadVideo(url)),
            Signal::Shortcut(keystroke) => self.runtime.press(keystroke, cx),
            Signal::Focused => cx.emit(Event::Focused),
            Signal::SponsorBlock(request) => self.answer(request, cx),
            Signal::Reader(style) => cx.emit(Event::ReaderStyle(style)),
            Signal::Fullscreen(contains) => cx.emit(Event::Fullscreen(contains)),
            Signal::Internal(message) => cx.emit(Event::Internal(message)),
            Signal::Submitted(submission) => cx.emit(Event::Submitted(submission)),
            Signal::Matches(_)
            | Signal::History(_)
            | Signal::Audio(_)
            | Signal::Track(_)
            | Signal::Title(_)
            | Signal::Started(_)
            | Signal::Source(_)
            | Signal::Finished
            | Signal::Cancelled
            | Signal::Permission(_)
            | Signal::Login(_)
            | Signal::Crashed(_) => {}
        }
    }

    pub fn origin(&self) -> Option<Origin> {
        self.url.as_ref().and_then(Origin::of)
    }

    pub fn prompt(&self) -> Option<&PermissionPrompt> {
        self.prompts.first()
    }

    pub fn asked(&self) -> &BTreeSet<Kind> {
        &self.asked
    }

    fn queued(&self, kind: Kind) -> usize {
        self.prompts
            .iter()
            .filter(|prompt| prompt.kind == kind)
            .count()
    }

    fn ask(&mut self, prompt: PermissionPrompt) {
        if prompt.kind == Kind::Popups && self.queued(Kind::Popups) >= MAX_QUEUED_POPUPS {
            return;
        }
        if self.origin().as_ref() == Some(&prompt.origin) {
            self.asked.insert(prompt.kind);
        }
        self.prompts.push(prompt);
    }

    fn settle_where(
        &mut self,
        decide: impl Fn(&PermissionPrompt) -> Option<Access>,
        cx: &mut Context<Self>,
    ) {
        for prompt in mem::take(&mut self.prompts) {
            match decide(&prompt) {
                Some(access) => {
                    if let Some(url) = prompt.settle(access) {
                        cx.emit(Event::Opened(url, Disposition::Foreground));
                    }
                }
                None => self.prompts.push(prompt),
            }
        }
    }

    fn leave_origin(&mut self, next: &Url) {
        if Origin::of(next) != self.origin() {
            self.asked.clear();
        }
    }

    pub fn answer_once(&mut self, access: Access, cx: &mut Context<Self>) {
        let Some((origin, kind)) = self
            .prompt()
            .map(|first| (first.origin.clone(), first.kind))
        else {
            return;
        };
        let same = move |prompt: &PermissionPrompt| prompt.origin == origin && prompt.kind == kind;
        self.settle_where(|prompt| same(prompt).then_some(access), cx);
        cx.notify();
    }

    pub fn apply_permissions(&mut self, cx: &mut Context<Self>) {
        let runtime = Rc::clone(&self.runtime);
        self.settle_where(
            |prompt| access(runtime.permission(&prompt.origin, prompt.kind)),
            cx,
        );
        cx.notify();
    }

    pub fn clear_site_data(&self) -> Option<impl Future<Output = Result<()>> + use<>> {
        let origin = self.origin()?;
        Some(self.native.as_ref()?.clear_site_data(&origin))
    }

    fn answer(&self, request: Request, cx: &mut Context<Self>) {
        let video = request.video.clone();
        let answer = self.runtime.sponsorblock_answer(request);
        let reply = cx.background_spawn(async move { answer().json() });
        cx.spawn(async move |view, cx| {
            let json = reply.await;
            view.update(cx, |view, _| view.post_to_video(&video, &json))
                .ok();
        })
        .detach();
    }

    fn post_where(&self, showing: impl FnOnce(&Url) -> bool, json: &str) {
        let Some(native) = &self.native else {
            return;
        };
        if native.source().as_ref().is_some_and(showing) {
            native.post(json);
        }
    }

    fn post_to_video(&self, video: &VideoId, json: &str) {
        self.post_where(
            |source| VideoId::from_url(source).as_ref() == Some(video),
            json,
        );
    }

    pub fn post_to(&self, page: Page, json: &str) {
        self.post_where(|source| Page::of(source) == Some(page), json);
    }

    fn emit_visit(&self, event: fn(Visit) -> Event, cx: &mut Context<Self>) {
        if let Some(visit) = self.visit() {
            cx.emit(event(visit));
        }
    }
}

impl EventEmitter<Event> for WebView {}

pub fn surface(view: Entity<WebView>, cutouts: Cutouts, corner_px: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, cx| {
            let scale = window.scale_factor();
            let placement = Placement {
                frame: frame(bounds, scale, corner_px),
                visible: visible(bounds, window.content_mask().bounds, scale),
                cutouts: cutouts.within(bounds, scale),
            };
            view.update(cx, |view, _| view.place(placement));
        },
    )
    .size_full()
}
