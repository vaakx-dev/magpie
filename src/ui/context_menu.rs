use gpui::{
    App, ClipboardItem, Context, Div, Focusable, MouseDownEvent, Pixels, Point, SharedString,
    Stateful, Window, anchored, div, prelude::*, px, rgba,
};
use magpie_engine::tracking;
use url::Url;

use super::{
    Back, Forward, HardReload, NewTab, Reload, ShowDownloads, ShowHistory, ToggleSidebar,
    browser::{Browser, Popover},
    command,
    icon::Icon,
    menu::{divider, heading, line},
    session::Partner,
    space::theme,
    surface::{Colors, PANEL_CORNER_PX, panel},
};
use crate::{
    internal::settings::Section as SettingsSection,
    locale::Text,
    storage::{
        arrange::Item,
        profile::ProfileId,
        session::{self, FolderId, Section, Space, SpaceId, TabId},
    },
    webview::media::{Control, Playback},
};

const WIDTH_PX: f32 = 232.0;
const WINDOW_MARGIN_PX: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Tab(TabId),
    Favorite(usize),
    Space(SpaceId),
    Folder(FolderId),
    AddressBar,
    Navigation,
    Media(TabId),
    Sidebar,
    Downloads,
}

pub struct Menu {
    target: Target,
    position: Point<Pixels>,
}

#[derive(Clone)]
enum Action {
    ReloadTab(TabId),
    SleepTab(TabId),
    Move(TabId, Section),
    ToggleFavorite(TabId),
    OpenFavorite(usize),
    EditFavorite(usize),
    RemoveFavorite(usize),
    Duplicate(TabId),
    SplitActive,
    Split(Partner),
    ToggleSound(TabId),
    MoveItemToSpace(Item, SpaceId),
    ToggleFolder(FolderId),
    AssignProfile(SpaceId, ProfileId),
    ManageProfiles,
    NewTabInSpace(SpaceId),
    NewSpace,
    ArchiveToday,
    Copy(String),
    Close(TabId),
    CloseOthers(TabId),
    CloseBelow(TabId),
    AddressCut,
    AddressCopy,
    AddressPaste,
    AddressSelectAll,
    AddressEdit,
    PasteAndGo(String),
    GoBack,
    GoForward,
    ReloadActive,
    HardReloadActive,
    ShowHistory,
    FocusTab(TabId),
    MediaControl(TabId, Control),
    DismissMedia,
    NewTab,
    ReopenClosed,
    ToggleSidebar,
    ShowDownloads,
    ClearDownloads,
}

struct Entry {
    icon: Icon,
    label: SharedString,
    action: Action,
}

struct Group {
    heading: Option<&'static str>,
    entries: Vec<Entry>,
}

fn entry(icon: Icon, label: impl Into<SharedString>, action: Action) -> Entry {
    Entry {
        icon,
        label: label.into(),
        action,
    }
}

fn group(entries: Vec<Entry>) -> Group {
    Group {
        heading: None,
        entries,
    }
}

fn pin_entry(id: TabId, section: Section) -> Entry {
    let (label, target) = match section {
        Section::Pinned => ("Unpin tab", Section::Today),
        Section::Today => ("Pin tab", Section::Pinned),
    };
    entry(Icon::Pin, label, Action::Move(id, target))
}

fn favorite_entry(id: TabId, favorited: bool) -> Entry {
    let label = match favorited {
        true => "Remove from Favorites",
        false => "Add to Favorites",
    };
    entry(Icon::Star, label, Action::ToggleFavorite(id))
}

fn sound_entry(id: TabId, muted: bool) -> Entry {
    let (icon, label) = match muted {
        true => (Icon::Volume, "Unmute tab"),
        false => (Icon::VolumeMuted, "Mute tab"),
    };
    entry(icon, label, Action::ToggleSound(id))
}

fn split_entry(action: Action) -> Entry {
    entry(Icon::Columns2, "Open in Split View", action)
}

fn copy_entry(url: &str) -> Entry {
    entry(Icon::Link, "Copy URL", Action::Copy(url.to_owned()))
}

fn clean_copy_entry(url: &str) -> Option<Entry> {
    let parsed = Url::parse(url).ok()?;
    let clean = tracking::stripped(&parsed)?;
    Some(entry(
        Icon::Shield,
        "Copy clean URL",
        Action::Copy(clean.to_string()),
    ))
}

fn clipboard_text(cx: &App) -> Option<String> {
    cx.read_from_clipboard()
        .and_then(|item| item.text())
        .filter(|text| !text.trim().is_empty())
}

fn card(colors: &Colors) -> Stateful<Div> {
    panel(colors)
        .id("context-menu")
        .w(px(WIDTH_PX))
        .max_h_full()
        .overflow_y_scroll()
        .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
}

impl Browser {
    pub(super) fn context_menu_opener(
        &self,
        target: Target,
        cx: &mut Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |browser, event: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            browser.popover = Some(Popover::Context(Menu {
                target,
                position: event.position,
            }));
            cx.notify();
        })
    }

    fn split_action(&self, id: TabId) -> Option<Action> {
        match self.current().active == Some(id) {
            true => (!self.split_active()).then_some(Action::SplitActive),
            false => self.partner(id).map(Action::Split),
        }
    }

    fn space_group(&self, item: Item) -> Group {
        let current = self.current().id;
        let entries = self
            .store
            .session
            .spaces
            .iter()
            .filter(|space| space.id != current)
            .map(|space| {
                let action = Action::MoveItemToSpace(item, space.id);
                entry(theme(space).icon, space.name.clone(), action)
            })
            .collect();
        Group {
            heading: Some("Move to Space"),
            entries,
        }
    }

    fn tab_close_group(&self, id: TabId, section: Section) -> Group {
        let today = &self.current().today;
        let has_others = today.iter().any(|tab| tab.id != id);
        let has_below = section == Section::Today
            && today
                .iter()
                .position(|tab| tab.id == id)
                .is_some_and(|index| index + 1 < today.len());
        let entries = [
            Some(entry(Icon::X, "Close tab", Action::Close(id))),
            has_others.then(|| entry(Icon::X, "Close other tabs", Action::CloseOthers(id))),
            has_below.then(|| entry(Icon::X, "Close tabs below", Action::CloseBelow(id))),
        ];
        group(entries.into_iter().flatten().collect())
    }

    fn tab_groups(&self, id: TabId, cx: &App) -> Vec<Group> {
        let space = self.current();
        let (Some(tab), Some(section)) = (space.tab(id), space.section(id)) else {
            return Vec::new();
        };
        let favorited = space.favorites.iter().any(|link| link.url == tab.url());
        let arrange = [
            Some(entry(Icon::RotateCw, "Reload tab", Action::ReloadTab(id))),
            Some(pin_entry(id, section)),
            Some(favorite_entry(id, favorited)),
            Some(entry(Icon::Copy, "Duplicate tab", Action::Duplicate(id))),
            self.split_action(id).map(split_entry),
            self.muted(id, cx).map(|muted| sound_entry(id, muted)),
            self.can_sleep(id, cx)
                .then(|| entry(Icon::Moon, "Sleep tab", Action::SleepTab(id))),
        ];
        let urls = [Some(copy_entry(tab.url())), clean_copy_entry(tab.url())];
        vec![
            group(arrange.into_iter().flatten().collect()),
            self.space_group(Item::Tab(id)),
            group(urls.into_iter().flatten().collect()),
            self.tab_close_group(id, section),
        ]
    }

    fn favorite_groups(&self, index: usize) -> Vec<Group> {
        let Some(link) = self.current().favorites.get(index) else {
            return Vec::new();
        };
        let page = session::Pane {
            url: link.url.clone(),
            title: link.title.clone(),
        };
        let primary = [
            Some(entry(
                Icon::SquarePlus,
                "Open in New Tab",
                Action::OpenFavorite(index),
            )),
            Some(split_entry(Action::Split(Partner::Page(page)))),
            Some(copy_entry(&link.url)),
            clean_copy_entry(&link.url),
        ];
        vec![
            group(primary.into_iter().flatten().collect()),
            group(vec![
                entry(Icon::Pencil, "Edit bookmark…", Action::EditFavorite(index)),
                entry(
                    Icon::Star,
                    "Remove from Favorites",
                    Action::RemoveFavorite(index),
                ),
            ]),
        ]
    }

    fn folder_groups(&self, id: FolderId) -> Vec<Group> {
        let Some(folder) = self.current().folder(id) else {
            return Vec::new();
        };
        let (icon, label) = match folder.collapsed {
            true => (Icon::FolderOpen, "Expand folder"),
            false => (Icon::Folder, "Collapse folder"),
        };
        vec![
            group(vec![entry(icon, label, Action::ToggleFolder(id))]),
            self.space_group(Item::Folder(id)),
        ]
    }

    fn profile_group(&self, space: &Space) -> Group {
        let entries = self
            .named_profiles()
            .into_iter()
            .map(|profile| {
                let icon = match profile.id == space.profile {
                    true => Icon::Check,
                    false => Icon::User,
                };
                let label = profile.name().to_owned();
                entry(icon, label, Action::AssignProfile(space.id, profile.id))
            })
            .collect();
        Group {
            heading: Some(self.text(Text::Profile)),
            entries,
        }
    }

    fn space_groups(&self, id: SpaceId) -> Vec<Group> {
        let Some(space) = self.store.session.space(id) else {
            return Vec::new();
        };
        let private = self.store.role().private();
        let can_archive = self.current().id == id && !space.today.is_empty();
        let actions = [
            Some(entry(Icon::Plus, "New tab", Action::NewTabInSpace(id))),
            (!private).then(|| entry(Icon::Layers, "New space", Action::NewSpace)),
            can_archive.then(|| entry(Icon::Archive, "Archive today's tabs", Action::ArchiveToday)),
        ];
        let mut groups = vec![group(actions.into_iter().flatten().collect())];
        if !private {
            groups.push(self.profile_group(space));
            groups.push(group(vec![entry(
                Icon::Settings,
                self.text(Text::ManageProfiles),
                Action::ManageProfiles,
            )]));
        }
        groups
    }

    fn address_bar_groups(&self, cx: &App) -> Vec<Group> {
        let clip = clipboard_text(cx);
        if let Some(field) = self.address_field() {
            let field = field.read(cx);
            let selected = field.has_selection();
            let edit = [
                selected.then(|| entry(Icon::Copy, "Cut", Action::AddressCut)),
                selected.then(|| entry(Icon::Copy, "Copy", Action::AddressCopy)),
                clip.as_ref()
                    .map(|_| entry(Icon::Clipboard, "Paste", Action::AddressPaste)),
                clip.map(|text| entry(Icon::ArrowRight, "Paste and Go", Action::PasteAndGo(text))),
            ];
            let select = (!field.is_empty())
                .then(|| entry(Icon::Check, "Select All", Action::AddressSelectAll));
            return vec![
                group(edit.into_iter().flatten().collect()),
                group(select.into_iter().collect()),
            ];
        }
        let url = self
            .active_view()
            .and_then(|view| view.read(cx).url().map(Url::to_string));
        let address = [
            url.as_deref().map(copy_entry),
            url.as_deref().and_then(clean_copy_entry),
            clip.map(|text| entry(Icon::ArrowRight, "Paste and Go", Action::PasteAndGo(text))),
            Some(entry(Icon::Pencil, "Edit address", Action::AddressEdit)),
        ];
        let page = match url.is_some() {
            true => vec![
                entry(Icon::RotateCw, "Reload", Action::ReloadActive),
                entry(Icon::RotateCw, "Hard reload", Action::HardReloadActive),
            ],
            false => Vec::new(),
        };
        vec![group(address.into_iter().flatten().collect()), group(page)]
    }

    fn navigation_groups(&self, cx: &App) -> Vec<Group> {
        let view = self.active_view().map(|view| view.read(cx));
        let back = view.is_some_and(|view| view.can_go_back());
        let forward = view.is_some_and(|view| view.can_go_forward());
        let has_page = view.is_some_and(|view| view.url().is_some());
        let nav = [
            back.then(|| entry(Icon::ArrowLeft, "Back", Action::GoBack)),
            forward.then(|| entry(Icon::ArrowRight, "Forward", Action::GoForward)),
            has_page.then(|| entry(Icon::RotateCw, "Reload", Action::ReloadActive)),
            has_page.then(|| entry(Icon::RotateCw, "Hard reload", Action::HardReloadActive)),
            self.current()
                .active
                .map(|id| entry(Icon::Copy, "Duplicate tab", Action::Duplicate(id))),
        ];
        vec![
            group(nav.into_iter().flatten().collect()),
            group(vec![entry(Icon::History, "History", Action::ShowHistory)]),
        ]
    }

    fn media_groups(&self, tab: TabId, cx: &App) -> Vec<Group> {
        let Some(playback) = self.media_playback(tab, cx) else {
            return Vec::new();
        };
        let (play_icon, play_label) = match playback {
            Playback::Playing => (Icon::Pause, "Pause"),
            Playback::Paused => (Icon::Play, "Play"),
        };
        let controls = [
            Some(entry(
                Icon::ExternalLink,
                "Focus playing tab",
                Action::FocusTab(tab),
            )),
            Some(entry(
                play_icon,
                play_label,
                Action::MediaControl(tab, Control::Toggle),
            )),
            Some(entry(
                Icon::SkipBack,
                "Previous track",
                Action::MediaControl(tab, Control::Previous),
            )),
            Some(entry(
                Icon::SkipForward,
                "Next track",
                Action::MediaControl(tab, Control::Next),
            )),
            self.muted(tab, cx).map(|muted| sound_entry(tab, muted)),
        ];
        let url = self.media_url(tab, cx);
        let extra = [
            url.as_deref().map(copy_entry),
            (playback == Playback::Paused)
                .then(|| entry(Icon::X, "Dismiss player", Action::DismissMedia)),
        ];
        vec![
            group(controls.into_iter().flatten().collect()),
            group(extra.into_iter().flatten().collect()),
        ]
    }

    fn sidebar_groups(&self) -> Vec<Group> {
        let private = self.store.role().private();
        let has_today = !self.current().today.is_empty();
        let tabs = [
            Some(entry(Icon::Plus, self.text(Text::NewTab), Action::NewTab)),
            (!self.closed.is_empty())
                .then(|| entry(Icon::History, "Reopen closed tab", Action::ReopenClosed)),
            (!private).then(|| entry(Icon::Layers, "New space", Action::NewSpace)),
            has_today.then(|| entry(Icon::Archive, "Archive today's tabs", Action::ArchiveToday)),
        ];
        vec![
            group(tabs.into_iter().flatten().collect()),
            group(vec![entry(
                Icon::PanelLeftClose,
                "Hide sidebar",
                Action::ToggleSidebar,
            )]),
        ]
    }

    fn downloads_groups(&self, cx: &App) -> Vec<Group> {
        let finished = self.downloads.read(cx).finished();
        let entries = [
            Some(entry(
                Icon::Download,
                "Show downloads",
                Action::ShowDownloads,
            )),
            finished.then(|| entry(Icon::Trash, "Clear finished", Action::ClearDownloads)),
        ];
        vec![group(entries.into_iter().flatten().collect())]
    }

    fn groups(&self, target: Target, cx: &App) -> Vec<Group> {
        let groups = match target {
            Target::Tab(id) => self.tab_groups(id, cx),
            Target::Favorite(index) => self.favorite_groups(index),
            Target::Space(id) => self.space_groups(id),
            Target::Folder(id) => self.folder_groups(id),
            Target::AddressBar => self.address_bar_groups(cx),
            Target::Navigation => self.navigation_groups(cx),
            Target::Media(id) => self.media_groups(id, cx),
            Target::Sidebar => self.sidebar_groups(),
            Target::Downloads => self.downloads_groups(cx),
        };
        groups
            .into_iter()
            .filter(|group| !group.entries.is_empty())
            .collect()
    }

    fn edit_address_field(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut super::field::Field, &mut Context<super::field::Field>),
    ) {
        let Some(field) = self.address_field().cloned() else {
            return;
        };
        field.update(cx, change);
        field.focus_handle(cx).focus(window);
    }

    fn perform(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Action::ReloadTab(id) => self.reload_tab(id, cx),
            Action::SleepTab(id) => self.sleep_tab(id, cx),
            Action::Move(id, section) => self.move_tab(id, section, cx),
            Action::ToggleFavorite(id) => self.toggle_favorite_of(id, cx),
            Action::OpenFavorite(index) => self.open_favorite(index, command::Target::NewTab, cx),
            Action::EditFavorite(index) => self.start_editing_favorite(index, window, cx),
            Action::RemoveFavorite(index) => self.remove_favorite(index, cx),
            Action::Duplicate(id) => self.duplicate(id, cx),
            Action::SplitActive => self.split(window, cx),
            Action::Split(partner) => self.split_with(partner, cx),
            Action::ToggleSound(id) => self.toggle_sound(id, cx),
            Action::MoveItemToSpace(item, space) => self.move_to_space(item, space, cx),
            Action::ToggleFolder(id) => self.toggle_folder(id, cx),
            Action::AssignProfile(space, profile) => self.assign_profile(space, &profile, cx),
            Action::ManageProfiles => self.show_settings(SettingsSection::General, cx),
            Action::NewTabInSpace(space) => {
                self.switch_space(space, cx);
                self.new_tab(&NewTab, window, cx);
            }
            Action::NewSpace => self.new_space(cx),
            Action::ArchiveToday => self.archive_today(cx),
            Action::Copy(url) => cx.write_to_clipboard(ClipboardItem::new_string(url)),
            Action::Close(id) => self.close(id, cx),
            Action::CloseOthers(id) => self.close_other_tabs(id, cx),
            Action::CloseBelow(id) => self.close_tabs_below(id, cx),
            Action::AddressCut => {
                self.edit_address_field(window, cx, |field, cx| field.cut_selection(cx))
            }
            Action::AddressCopy => {
                self.edit_address_field(window, cx, |field, cx| field.copy_text(cx))
            }
            Action::AddressPaste => {
                self.edit_address_field(window, cx, |field, cx| field.paste_clipboard(cx))
            }
            Action::AddressSelectAll => {
                self.edit_address_field(window, cx, |field, cx| field.select_all_text(cx))
            }
            Action::AddressEdit => self.edit_address(window, cx),
            Action::PasteAndGo(text) => self.paste_and_go(&text, window, cx),
            Action::GoBack => self.back(&Back, window, cx),
            Action::GoForward => self.forward(&Forward, window, cx),
            Action::ReloadActive => self.reload(&Reload, window, cx),
            Action::HardReloadActive => self.hard_reload(&HardReload, window, cx),
            Action::ShowHistory => self.show_history(&ShowHistory, window, cx),
            Action::FocusTab(id) => self.activate(id, cx),
            Action::MediaControl(id, control) => self.control_media(id, control, cx),
            Action::DismissMedia => self.dismiss_media(cx),
            Action::NewTab => self.new_tab(&NewTab, window, cx),
            Action::ReopenClosed => self.reopen_closed(0, cx),
            Action::ToggleSidebar => self.toggle_sidebar(&ToggleSidebar, window, cx),
            Action::ShowDownloads => self.show_downloads(&ShowDownloads, window, cx),
            Action::ClearDownloads => self
                .downloads
                .update(cx, |downloads, cx| downloads.clear(cx)),
        }
    }

    fn keeps_address_focus(action: &Action) -> bool {
        matches!(
            action,
            Action::AddressCut
                | Action::AddressCopy
                | Action::AddressPaste
                | Action::AddressSelectAll
        )
    }

    fn entry(&self, index: usize, entry: Entry, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let hover = colors.overlay;
        let action = entry.action;
        line(entry.icon, entry.label, colors)
            .id(("context-menu-entry", index))
            .cursor_pointer()
            .hover(move |row| row.bg(rgba(hover)))
            .on_click(cx.listener(move |browser, _, window, cx| {
                if Self::keeps_address_focus(&action) {
                    browser.popover = None;
                    browser.perform(action.clone(), window, cx);
                    cx.notify();
                } else {
                    browser.dismiss_popover(window, cx);
                    browser.perform(action.clone(), window, cx);
                }
            }))
    }

    fn group(&self, position: usize, group: Group, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let entries = group
            .entries
            .into_iter()
            .enumerate()
            .map(|(index, entry)| self.entry(index, entry, cx));
        div()
            .id(("context-menu-group", position))
            .flex()
            .flex_col()
            .children(group.heading.map(|label| heading(label, colors).pb_1()))
            .children(entries)
    }

    pub(super) fn context_menu(
        &self,
        menu: &Menu,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let groups = self.groups(menu.target, cx);
        if groups.is_empty() {
            return None;
        }
        let colors = self.colors();
        let sections = groups
            .into_iter()
            .enumerate()
            .flat_map(|(position, group)| {
                let divider = (position > 0).then(|| divider(colors).into_any_element());
                let group = self.group(position, group, cx).into_any_element();
                divider.into_iter().chain([group])
            });
        let card = card(colors).children(sections.collect::<Vec<_>>());
        Some(
            anchored()
                .position(menu.position)
                .snap_to_window_with_margin(px(WINDOW_MARGIN_PX))
                .child(self.cutouts.see_through(PANEL_CORNER_PX).child(card)),
        )
    }
}
