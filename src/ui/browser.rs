#[cfg(test)]
mod tests;
mod view;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

use futures::StreamExt;
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, EntityId, FocusHandle, Focusable, Hsla,
    MouseButton, MouseDownEvent, NavigationDirection, PathPromptOptions, Subscription, Task,
    Window, canvas, div, prelude::*, px, relative, rgba, transparent_black,
};
use url::Url;

use super::{
    Back, CloseTab, CopyUrl, DuplicateTab, EditAddress, Find, FocusNextPane, Forward, HardReload,
    NewTab, NextSpace, OpenDevTools, OpenSettings, PreviousSpace, Print, Reload, SavePage,
    ShowBookmarks, ShowDownloads, ShowHistory, SplitView, SwapPanes, ToggleMute, TogglePinTab,
    ToggleReader, ToggleSidebar, ViewSource,
    command::{Choice, Command, CommandBar, Lookup, Mode, Options, Outcome, Sources, Target},
    context_menu,
    downloads::{Downloads, open_file, show_in_folder},
    drag::{FavoriteSpot, Hint},
    favicon::Favicons,
    favorite::Tiles,
    find,
    frame::INSET_PX,
    fullscreen::Fullscreen,
    menu::Layer,
    mini_player::Player,
    onboarding::Tour,
    password::{
        Inline, Look, Offer, Options as SheetOptions, Outcome as SheetOutcome, Sheet, Shown, Start,
    },
    peek::Peek,
    recovery::Notice as RecoveryNotice,
    resize::{Handle, SplitDivider},
    session::Pane,
    sidebar::Density,
    site,
    slide::Slide,
    space,
    surface::{Colors, PANEL_CORNER_PX, colors},
    thumbnail::Thumbnails,
    toast::Toast,
    toolbar,
    top_bar::TOP_BAR_HEIGHT_PX,
    window,
};
use crate::{
    address::destination,
    backdrop::{Backdrop, Surfaces},
    config::{Config, Layout, Scheme, Settings, Side, Sidebar, Startup, Switch},
    internal::{PAGES, Page, settings::Section as SettingsSection},
    locale::{Locale, Text},
    reader,
    storage::{
        Store, closed,
        recovery::Exit,
        session::{Section, Space, TabId},
    },
    system_theme,
    webview::{self, Cutouts, Runtime, Transfer, Visibility, WebView},
};

const SWEEP_INTERVAL: Duration = Duration::from_secs(10 * 60);
const REST_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reveal {
    Sidebar,
    Pill,
}

pub struct Passwords {
    sheet: Entity<Sheet>,
    _outcome: Subscription,
}

pub enum Popover {
    Library(super::library::Drawer),
    Menu(Vec<Layer>),
    Studio(Box<super::studio::Studio>),
    Context(context_menu::Menu),
    SiteInfo(site::Info),
    Passwords(Passwords),
}

impl Popover {
    fn back(&mut self) -> bool {
        match self {
            Popover::Studio(studio) => studio.cancel_capture(),
            Popover::Menu(layers) => layers.pop().is_some(),
            Popover::SiteInfo(info) => info.back(),
            Popover::Context(_) | Popover::Passwords(_) | Popover::Library(_) => false,
        }
    }
}

pub(super) struct Palette {
    bar: Entity<CommandBar>,
    _outcome: Subscription,
}

pub struct Browser {
    chrome: Colors,
    pub(super) runtime: Rc<Runtime>,
    pub(super) store: Store,
    pub(super) live: HashMap<TabId, Vec<Pane>>,
    presented_tab: Option<TabId>,
    pub(super) split_drop: bool,
    hovered_pane: Option<usize>,
    config: Config,
    system_scheme: Scheme,
    pub(super) reveal: Option<Reveal>,
    pub(super) popover: Option<Popover>,
    pub(super) offer: Option<Offer>,
    pub(super) save_after_unlock: Option<Offer>,
    pub(super) inline: Option<Inline>,
    pub(super) notice: Option<Shown>,
    pub(super) peek: Peek,
    pub(super) preview: Option<Pane>,
    pub(super) thumbnails: Thumbnails,
    pub(super) palette: Option<Palette>,
    pub(super) address_edit: Option<toolbar::Edit>,
    pub(super) sidebar_rename: Option<super::sidebar::Rename>,
    pub(super) site_anchor: site::Anchor,
    pub(super) find: Option<find::Card>,
    pub(super) toast: Option<Toast>,
    pub(super) status_toast: Option<Toast>,
    pub(super) cutouts: Cutouts,
    pub(super) downloads: Entity<Downloads>,
    pub(super) favicons: Entity<Favicons>,
    pub(super) closed: closed::Stack,
    pub(super) drop_hint: Option<Hint>,
    pub(super) swipe: super::sidebar::Swipe,
    pub(super) history_hold: Option<Task<()>>,
    pub(super) favorite_hint: Option<FavoriteSpot>,
    pub(super) tiles: Tiles,
    pub(super) resize: Handle,
    pub(super) split_divider: SplitDivider,
    slide: Slide,
    pub(super) player: Player,
    pub(super) fullscreen: Fullscreen,
    pub(super) recovery: Option<RecoveryNotice>,
    pub(super) onboarding: Option<Tour>,
    pub(super) focus: FocusHandle,
    pub(super) leaving: Option<Task<()>>,
    pub(super) history_refresh: Option<Task<()>>,
    _sweeper: Task<()>,
    _rester: Task<()>,
    _favicon_updates: Subscription,
    _download_updates: Subscription,
    _system_theme: Task<()>,
}

fn every(
    interval: Duration,
    chore: fn(&mut Browser, &mut Context<Browser>),
    cx: &mut Context<Browser>,
) -> Task<()> {
    cx.spawn(async move |browser, cx| {
        loop {
            cx.background_executor().timer(interval).await;
            if browser.update(cx, chore).is_err() {
                break;
            }
        }
    })
}

fn system_theme_watch(cx: &mut Context<Browser>) -> Task<()> {
    let mut changes = system_theme::changes();
    cx.spawn(async move |browser, cx| {
        while let Some(scheme) = changes.next().await {
            let followed = browser.update(cx, |browser, cx| browser.follow_system(scheme, cx));
            if followed.is_err() {
                break;
            }
        }
    })
}

impl Browser {
    pub fn new(
        runtime: Rc<Runtime>,
        mut store: Store,
        config: Config,
        cx: &mut Context<Self>,
    ) -> Self {
        let private = store.role().private();
        space::prepare(&mut store.session, private);
        let favicon_cache = store.favicons();
        let thumbnails = Thumbnails::new(store.thumbnails());
        let slide = Slide::new(config.settings.layout.sidebar);
        let favicons = cx.new(|_| Favicons::new(favicon_cache));
        let favicon_updates = cx.observe(&favicons, |_, _, cx| cx.notify());
        let downloads_file = store.downloads_file();
        let downloads = cx.new(|cx| Downloads::new(downloads_file, cx));
        let download_updates = cx.observe(&downloads, |browser, _, cx| {
            browser.refresh_pages(&[Page::Downloads], cx);
            browser.settle_toast(cx);
            browser.refresh_library_downloads(cx);
            cx.notify();
        });
        let system_scheme = system_theme::scheme();
        let mut browser = Self {
            chrome: *colors(config.settings.theme.resolve(system_scheme)),
            runtime,
            store,
            live: HashMap::new(),
            presented_tab: None,
            split_drop: false,
            hovered_pane: None,
            config,
            system_scheme,
            reveal: None,
            popover: None,
            offer: None,
            save_after_unlock: None,
            inline: None,
            notice: None,
            peek: Peek::default(),
            preview: None,
            thumbnails,
            palette: None,
            address_edit: None,
            sidebar_rename: None,
            site_anchor: site::Anchor::default(),
            find: None,
            toast: None,
            status_toast: None,
            cutouts: Cutouts::default(),
            downloads,
            favicons,
            closed: closed::Stack::default(),
            drop_hint: None,
            swipe: Default::default(),
            history_hold: None,
            favorite_hint: None,
            tiles: Tiles::default(),
            resize: Handle::default(),
            split_divider: SplitDivider::default(),
            slide,
            player: Player::default(),
            fullscreen: Fullscreen::default(),
            recovery: None,
            onboarding: None,
            focus: cx.focus_handle(),
            leaving: None,
            history_refresh: None,
            _sweeper: every(SWEEP_INTERVAL, Browser::sweep, cx),
            _rester: every(REST_INTERVAL, Browser::rest, cx),
            _favicon_updates: favicon_updates,
            _download_updates: download_updates,
            _system_theme: system_theme_watch(cx),
        };
        browser.sweep(cx);
        browser
    }

    pub fn start(
        &mut self,
        addresses: &[String],
        previous_exit: Exit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let general = self.settings().general.clone();
        match (general.startup, previous_exit) {
            (Startup::Restore, Exit::Clean) => self.resume(cx),
            (Startup::Restore, Exit::Unexpected) => self.recover(cx),
            (Startup::HomePage, _) => {
                self.archive_today(cx);
                let home = destination(&general.home_page, &general.search).url();
                self.open_in_new_tab(home, cx);
            }
            (Startup::NewTab, _) if addresses.is_empty() => {
                self.archive_today(cx);
                self.show_palette(Mode::Everything(Target::NewTab), String::new(), window, cx);
            }
            (Startup::NewTab, _) => self.archive_today(cx),
        }
        self.open_addresses(addresses, cx);
        self.offer_onboarding(cx);
    }

    pub(super) fn open_addresses(&mut self, addresses: &[String], cx: &mut Context<Self>) {
        let search = self.settings().general.search.clone();
        for address in addresses {
            self.open_in_new_tab(destination(address, &search).url(), cx);
        }
    }

    pub(super) fn settings(&self) -> &Settings {
        &self.config.settings
    }

    pub(super) fn layout(&self) -> Layout {
        match &self.popover {
            Some(Popover::Studio(studio)) => studio.layout(),
            _ => self.config.settings.layout,
        }
    }

    pub(super) fn desktop(&self) -> &crate::config::desktop::Desktop {
        match &self.popover {
            Some(Popover::Studio(studio)) => studio.desktop(),
            _ => &self.settings().desktop,
        }
    }

    pub(super) fn scheme(&self) -> Scheme {
        match &self.popover {
            Some(Popover::Studio(studio)) => studio.theme(),
            _ => self.settings().theme,
        }
        .resolve(self.system_scheme)
    }

    pub(super) fn locale(&self) -> Locale {
        self.settings().general.language.locale()
    }

    pub(super) fn text(&self, text: Text) -> &'static str {
        self.locale().text(text)
    }

    pub(super) fn colors(&self) -> &Colors {
        &self.chrome
    }

    pub(super) fn look(&self) -> Look {
        Look {
            colors: colors(self.scheme()),
            locale: self.locale(),
        }
    }

    pub(super) fn surfaces(&self) -> Surfaces {
        Surfaces {
            theme: Backdrop::from_rgba(colors(self.scheme()).canvas),
            dark: Backdrop::from_rgba(colors(Scheme::Dark).canvas),
        }
    }

    fn paint_backdrops(&self, cx: &mut Context<Self>) {
        let surfaces = self.surfaces();
        for pane in self.live.values().flatten() {
            pane.view.update(cx, |view, _| view.set_surfaces(surfaces));
        }
    }

    fn follow_system(&mut self, scheme: Scheme, cx: &mut Context<Self>) {
        self.system_scheme = scheme;
        self.paint_backdrops(cx);
        self.refresh_pages(&PAGES, cx);
        cx.notify();
    }

    pub(super) fn current(&self) -> &Space {
        self.store
            .session
            .active_space()
            .expect("the session always has an active space")
    }

    pub(super) fn current_mut(&mut self) -> &mut Space {
        self.store
            .session
            .active_space_mut()
            .expect("the session always has an active space")
    }

    pub(super) fn shown_views(&self) -> impl Iterator<Item = &Entity<WebView>> {
        self.preview
            .iter()
            .chain(
                self.store
                    .session
                    .active_tab()
                    .filter(|_| self.preview.is_none())
                    .and_then(|tab| self.live.get(&tab.id))
                    .into_iter()
                    .flatten(),
            )
            .map(|pane| &pane.view)
    }

    pub(super) fn active_view(&self) -> Option<&Entity<WebView>> {
        if let Some(preview) = &self.preview {
            return Some(&preview.view);
        }
        let tab = self.store.session.active_tab()?;
        let panes = self.live.get(&tab.id)?;
        panes.get(tab.focused_index()).map(|pane| &pane.view)
    }

    pub(super) fn open(&mut self, url: Url, target: Target, cx: &mut Context<Self>) {
        match (target, self.active_view().cloned()) {
            (Target::Current, Some(view)) => view.update(cx, |view, cx| view.open(url, cx)),
            _ => self.open_in_new_tab(url, cx),
        }
    }

    fn floating(&self) -> bool {
        self.find.is_some()
            || self.address_edit.is_some()
            || self.popover.is_some()
            || self.palette.is_some()
    }

    fn page_visibility(&self) -> Visibility {
        if self.floating() {
            Visibility::Shown
        } else {
            Visibility::Focused
        }
    }

    fn visibility(&self, tab: TabId, index: usize, view: EntityId) -> Visibility {
        let shown =
            self.preview.is_none() && self.onboarding.is_none() && self.fullscreen.shows(view);
        let Some(active) = self.store.session.active_tab().filter(|_| shown) else {
            return Visibility::Hidden;
        };
        match (tab == active.id, index == active.focused_index()) {
            (false, _) => Visibility::Hidden,
            (true, true) => self.page_visibility(),
            (true, false) => Visibility::Shown,
        }
    }

    fn show_views(&mut self, cx: &mut Context<Self>) {
        if let Some(preview) = &self.preview {
            let visibility = self.page_visibility();
            preview
                .view
                .update(cx, |view, cx| view.show(visibility, cx));
        }
        let current = self.current().active;
        let enabled = self.settings().general.auto_pip.on();
        let previous = std::mem::replace(&mut self.presented_tab, current);
        if enabled
            && previous != current
            && let Some(panes) = previous.and_then(|id| self.live.get(&id))
        {
            for pane in panes {
                pane.view.update(cx, |view, _| view.float_video());
            }
        }
        for (tab, panes) in &self.live {
            for (index, pane) in panes.iter().enumerate() {
                let visibility = self.visibility(*tab, index, pane.view.entity_id());
                pane.view.update(cx, |view, cx| {
                    if !enabled || (Some(*tab) == current && visibility != Visibility::Hidden) {
                        view.dock_video();
                    }
                    view.show(visibility, cx);
                });
            }
        }
    }

    pub(super) fn split_active(&self) -> bool {
        self.store
            .session
            .active_tab()
            .is_some_and(|tab| tab.panes().len() > 1)
    }

    pub(super) fn toggle_split(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.split_active() {
            true => self.unsplit(cx),
            false => self.split(window, cx),
        }
    }

    pub(super) fn with_view(
        &mut self,
        cx: &mut Context<Self>,
        action: impl FnOnce(&mut WebView, &mut Context<WebView>),
    ) {
        if let Some(view) = self.active_view().cloned() {
            view.update(cx, action);
        }
    }

    fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        match command {
            Command::Customize => self.customize(window, cx),
            Command::ToggleSidebar => self.toggle_sidebar(&ToggleSidebar, window, cx),
            Command::Settings => self.show_page(Page::Settings, cx),
            Command::SplitView => self.split(window, cx),
            Command::Unsplit => self.unsplit(cx),
            Command::NewSpace => self.new_space(cx),
            Command::PinTab => self.move_active(Section::Pinned, cx),
            Command::UnpinTab => self.move_active(Section::Today, cx),
            Command::PinInNewFolder => self.pin_in_new_folder(cx),
            Command::ToggleFavorite => self.toggle_favorite(cx),
            Command::CloseTab => self.close_tab(&CloseTab, window, cx),
            Command::Reload => self.reload(&Reload, window, cx),
            Command::FindInPage => self.open_find(&Find, window, cx),
            Command::Print => self.print(&Print, window, cx),
            Command::SavePage => self.save_page(&SavePage, window, cx),
            Command::DevTools => self.open_dev_tools(&OpenDevTools, window, cx),
            Command::ReaderMode => self.toggle_reader(&ToggleReader, window, cx),
            Command::DarkMode => self.toggle_dark_mode(cx),
            Command::Downloads => self.toggle_downloads(window, cx),
        }
    }

    pub(super) fn show_palette(
        &mut self,
        mode: Mode,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let browser = cx.weak_entity();
        let lookup: Lookup = Box::new(move |query, cx| {
            browser
                .read_with(cx, |browser, _| browser.results(query))
                .unwrap_or_default()
        });
        let options = Options {
            mode,
            text,
            colors: colors(self.scheme()),
            search: self.settings().general.search.clone(),
            locale: self.locale(),
        };
        let sources = Sources {
            lookup,
            favicons: self.favicons.clone(),
            downloads: self.downloads.clone(),
        };
        let bar = cx.new(|cx| CommandBar::new(options, sources, cx));
        let outcome = cx.subscribe_in(&bar, window, |browser, _, outcome: &Outcome, window, cx| {
            browser.hide_palette(window, cx);
            if let Outcome::Chosen(choice) = outcome {
                browser.choose(choice.clone(), window, cx);
            }
        });
        bar.focus_handle(cx).focus(window);
        self.palette = Some(Palette {
            bar,
            _outcome: outcome,
        });
        cx.notify();
    }

    pub(super) fn toggle_downloads(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mode = self
            .palette
            .as_ref()
            .map(|palette| palette.bar.read(cx).mode());
        match mode {
            Some(Mode::Downloads) => self.hide_palette(window, cx),
            _ => self.show_palette(Mode::Downloads, String::new(), window, cx),
        }
    }

    pub(super) fn pick_folder(
        &self,
        cx: &mut Context<Self>,
    ) -> impl Future<Output = Option<PathBuf>> + use<> {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(self.text(Text::UseThisFolder).into()),
        });
        async move {
            let chosen = picked.await.ok().and_then(|paths| paths.ok()).flatten();
            chosen.and_then(|paths| paths.into_iter().next())
        }
    }

    pub(super) fn download_video(&mut self, video: &Url, cx: &mut Context<Self>) {
        let downloads = &self.settings().general.downloads;
        if downloads.ask.on() {
            return self.download_video_where_asked(video.clone(), cx);
        }
        let Some(target) = downloads.folder.clone().or_else(webview::default_downloads) else {
            return;
        };
        self.stream_video(video, &target, cx);
    }

    fn download_video_where_asked(&mut self, video: Url, cx: &mut Context<Self>) {
        let picked = self.pick_folder(cx);
        cx.spawn(async move |browser, cx| {
            let Some(folder) = picked.await else {
                return;
            };
            browser
                .update(cx, |browser, cx| browser.stream_video(&video, &folder, cx))
                .ok();
        })
        .detach();
    }

    fn stream_video(&mut self, video: &Url, target: &Path, cx: &mut Context<Self>) {
        let id = self.downloads.update(cx, |downloads, cx| {
            downloads.stream(video.as_str(), target, cx)
        });
        self.announce(id, cx);
    }

    pub(super) fn track_download(&mut self, transfer: &Transfer, cx: &mut Context<Self>) {
        let id = self
            .downloads
            .update(cx, |downloads, cx| downloads.track(transfer.clone(), cx));
        self.announce(id, cx);
    }

    pub(super) fn close_current_tab_palette(&mut self, cx: &App) {
        let current_tab = Mode::Everything(Target::Current);
        if self
            .palette
            .as_ref()
            .is_some_and(|palette| palette.bar.read(cx).mode() == current_tab)
        {
            self.palette = None;
        }
    }

    fn hide_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = None;
        self.focus.focus(window);
        cx.notify();
    }

    fn choose(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        match choice {
            Choice::Open(url, target) => self.open(url, target, cx),
            Choice::Activate(id) => self.activate(id, cx),
            Choice::Restore(id) => self.restore(id, cx),
            Choice::Run(command) => self.run(command, window, cx),
            Choice::OpenFile(path) => open_file(&path),
            Choice::ShowFile(path) => show_in_folder(&path),
        }
    }

    pub(super) fn change_settings(
        &mut self,
        change: impl FnOnce(&mut Settings),
        cx: &mut Context<Self>,
    ) {
        let keys = self.settings().desktop.input.keys.clone();
        change(&mut self.config.settings);
        if keys != self.settings().desktop.input.keys {
            cx.clear_key_bindings();
            cx.bind_keys(super::bindings(&self.settings().desktop.input));
        }
        self.reveal = None;
        self.config.save(self.store.writer());
        self.apply_settings(cx);
        window::share_settings(self.settings(), cx);
    }

    pub(super) fn adopt_settings(&mut self, settings: &Settings, cx: &mut Context<Self>) {
        if self.config.settings == *settings {
            return;
        }
        self.config.settings = settings.clone();
        self.apply_settings(cx);
    }

    fn apply_settings(&mut self, cx: &mut Context<Self>) {
        self.runtime
            .shortcuts(super::page_bindings(&self.settings().desktop.input));
        let shield_changed = self.runtime.privacy().shield != self.settings().privacy.shield;
        self.runtime.configure(self.settings());
        for pane in self.live.values().flatten() {
            pane.view.update(cx, |view, _| {
                view.apply_settings();
                if shield_changed {
                    view.refresh_shield();
                }
            });
        }
        self.paint_backdrops(cx);
        self.refresh_pages(&PAGES, cx);
        cx.notify();
    }

    pub(super) fn toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.change_settings(
            |settings| settings.layout.sidebar = settings.layout.sidebar.toggled(),
            cx,
        );
    }

    pub(super) fn reveal(&mut self, reveal: Reveal, showing: bool, cx: &mut Context<Self>) {
        match showing {
            true => self.reveal = Some(reveal),
            false if self.reveal == Some(reveal) => self.reveal = None,
            false => return,
        }
        cx.notify();
    }

    fn open_settings(&mut self, _: &OpenSettings, _: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Settings, cx);
    }

    pub(super) fn show_downloads(
        &mut self,
        _: &ShowDownloads,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_page(Page::Downloads, cx);
    }

    pub(super) fn show_history(&mut self, _: &ShowHistory, _: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::History, cx);
    }

    pub(super) fn show_passwords(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_passwords_at(Start::List, window, cx);
    }

    fn follow_sheet(
        &mut self,
        outcome: &SheetOutcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match outcome {
            SheetOutcome::Said(notice) => self.say(notice, cx),
            SheetOutcome::Manage => {
                self.dismiss_popover(window, cx);
                self.show_settings(SettingsSection::Passwords, cx);
            }
            SheetOutcome::Close | SheetOutcome::AddLogin | SheetOutcome::View(_) => {
                self.dismiss_popover(window, cx)
            }
        }
    }

    pub(super) fn show_passwords_at(
        &mut self,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let options = SheetOptions {
            keyring: window::keyring(cx),
            page: self.active_view().cloned(),
            look: self.look(),
            start,
        };
        let sheet = cx.new(|cx| Sheet::new(options, window, cx));
        let outcome = cx.subscribe_in(
            &sheet,
            window,
            |browser, _, outcome: &SheetOutcome, window, cx| {
                browser.follow_sheet(outcome, window, cx)
            },
        );
        self.popover = Some(Popover::Passwords(Passwords {
            sheet,
            _outcome: outcome,
        }));
        cx.notify();
    }

    pub(super) fn dismiss_popover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.popover = None;
        self.focus.focus(window);
        cx.notify();
    }

    pub(super) fn step_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.popover.as_mut().is_some_and(Popover::back) {
            true => cx.notify(),
            false => self.dismiss_popover(window, cx),
        }
    }

    fn release_page_focus(&mut self, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        for view in self.shown_views() {
            view.read(cx).blur();
        }
    }

    fn close_login_dropdown(&mut self, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::forget_login_field);
    }

    fn focus_unclaimed(&mut self, _: &MouseDownEvent, window: &mut Window, _: &mut Context<Self>) {
        if !window.default_prevented() {
            self.focus.focus(window);
        }
    }

    pub(super) fn new_tab(&mut self, _: &NewTab, window: &mut Window, cx: &mut Context<Self>) {
        self.show_palette(Mode::Everything(Target::NewTab), String::new(), window, cx);
    }

    fn edit_address_action(
        &mut self,
        _: &EditAddress,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.address_edit = None;
        let address = self.current_address(cx);
        self.show_palette(Mode::Everything(Target::Current), address, window, cx);
    }

    pub(super) fn back(&mut self, _: &Back, _: &mut Window, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::back);
    }

    pub(super) fn forward(&mut self, _: &Forward, _: &mut Window, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::forward);
    }

    pub(super) fn reload(&mut self, _: &Reload, _: &mut Window, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::reload);
    }

    pub(super) fn hard_reload(&mut self, _: &HardReload, _: &mut Window, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::hard_reload);
    }

    pub(super) fn print(&mut self, _: &Print, _: &mut Window, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::print);
    }

    pub(super) fn save_page(&mut self, _: &SavePage, _: &mut Window, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::save_page);
    }

    pub(super) fn open_dev_tools(
        &mut self,
        _: &OpenDevTools,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.with_view(cx, WebView::open_dev_tools);
    }

    pub(super) fn toggle_reader(
        &mut self,
        _: &ToggleReader,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.with_view(cx, WebView::toggle_reader);
    }

    pub(super) fn active_page(&self, cx: &App) -> Option<Url> {
        self.active_view()
            .and_then(|view| view.read(cx).url().cloned())
    }

    pub(super) fn toggle_dark_mode(&mut self, cx: &mut Context<Self>) {
        let Some(page) = self.active_page(cx) else {
            return;
        };
        match self.store.role().private() {
            true => {
                self.runtime.override_dark_mode(&page);
                self.apply_settings(cx);
            }
            false => self.change_settings(|settings| settings.dark_mode.toggle(&page), cx),
        }
    }

    pub(super) fn keep_reader_style(&mut self, style: reader::Config, cx: &mut Context<Self>) {
        if self.settings().reader != style {
            self.change_settings(|settings| settings.reader = style, cx);
        }
    }

    pub(super) fn stop(&mut self, cx: &mut Context<Self>) {
        self.with_view(cx, WebView::stop);
    }

    fn close_tab(&mut self, _: &CloseTab, _: &mut Window, cx: &mut Context<Self>) {
        if self.preview.is_some() {
            self.dismiss_preview(cx);
            return;
        }
        let Some(tab) = self.store.session.active_tab() else {
            return;
        };
        if tab.panes().len() > 1 && !self.store.session.is_favorite(tab.id) {
            self.close_pane(tab.focused_index(), cx);
            return;
        }
        self.close(tab.id, cx);
    }

    fn split_view(&mut self, _: &SplitView, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_split(window, cx);
    }

    fn swap_panes_action(&mut self, _: &SwapPanes, _: &mut Window, cx: &mut Context<Self>) {
        self.swap_panes(cx);
    }

    fn focus_next_pane_action(
        &mut self,
        _: &FocusNextPane,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_next_pane(cx);
    }

    fn show_bookmarks(&mut self, _: &ShowBookmarks, _: &mut Window, cx: &mut Context<Self>) {
        self.show_page(Page::Bookmarks, cx);
    }

    fn view_source(&mut self, _: &ViewSource, _: &mut Window, cx: &mut Context<Self>) {
        let Some(url) = self
            .active_view()
            .and_then(|view| view.read(cx).url().cloned())
        else {
            return;
        };
        if !matches!(url.scheme(), "http" | "https") {
            return;
        }
        if let Ok(source_url) = Url::parse(&format!("view-source:{url}")) {
            self.open(source_url, Target::NewTab, cx);
        }
    }

    fn copy_url(&mut self, _: &CopyUrl, _: &mut Window, cx: &mut Context<Self>) {
        let Some(url) = self
            .active_view()
            .and_then(|view| view.read(cx).url().map(Url::to_string))
        else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(url));
        self.show_notice(self.text(Text::CopiedCurrentUrl).to_owned(), cx);
    }

    fn next_space_action(&mut self, _: &NextSpace, _: &mut Window, cx: &mut Context<Self>) {
        self.step_space(crate::storage::session::Direction::Forward, cx);
    }

    fn previous_space_action(&mut self, _: &PreviousSpace, _: &mut Window, cx: &mut Context<Self>) {
        self.step_space(crate::storage::session::Direction::Backward, cx);
    }

    fn toggle_mute_action(&mut self, _: &ToggleMute, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.current().active {
            self.toggle_sound(id, cx);
        }
    }

    fn toggle_pin_tab_action(&mut self, _: &TogglePinTab, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.current().active else {
            return;
        };
        let target = match self.current().section(id) {
            Some(Section::Pinned) => Section::Today,
            _ => Section::Pinned,
        };
        self.move_tab(id, target, cx);
    }

    fn duplicate_tab_action(&mut self, _: &DuplicateTab, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.current().active {
            self.duplicate(id, cx);
        }
    }
}
