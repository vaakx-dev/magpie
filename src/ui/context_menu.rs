use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, Div, Focusable, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Stateful, Window, anchored, canvas,
    div, prelude::*, px, relative, rgba,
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
    sidebar::RenameTarget,
    space::{THEMES, theme},
    surface::{
        CONTROL_CORNER_PX, Colors, INNER_CORNER_PX, PANEL_CORNER_PX, ROW_HEIGHT_PX, panel, tint,
    },
};
use crate::{
    internal::settings::Section as SettingsSection,
    locale::Text,
    storage::{
        arrange::Item,
        profile::ProfileId,
        session::{self, Direction, FolderId, Section, Space, SpaceId, TabId},
    },
    webview::media::{Control, Playback},
};

const WIDTH_PX: f32 = 232.0;
const WINDOW_MARGIN_PX: f32 = 8.0;
const VOLUME_ICON_PX: f32 = 14.0;
const VOLUME_BUTTON_PX: f32 = 22.0;
const VOLUME_TRACK_HIT_PX: f32 = 16.0;
const VOLUME_TRACK_HEIGHT_PX: f32 = 4.0;
const VOLUME_THUMB_PX: f32 = 10.0;
const VOLUME_PERCENT_WIDTH_PX: f32 = 30.0;
const VOLUME_ROW_ALPHA: u8 = 0x09;
const VOLUME_TRACK_ALPHA: u8 = 0x28;
const SPLIT_TOGGLE_WIDTH_PX: f32 = 28.0;
const SPLIT_DIVIDER_HEIGHT_PX: f32 = 14.0;
const CHEVRON_ICON_PX: f32 = 13.0;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dropdown {
    MoveToSpace,
    CopyUrl,
    CloseTab,
}

pub struct Menu {
    target: Target,
    position: Point<Pixels>,
    expanded: Option<Dropdown>,
    volume_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    dragging_volume: bool,
}

impl Menu {
    pub fn new(target: Target, position: Point<Pixels>) -> Self {
        Self {
            target,
            position,
            expanded: None,
            volume_bounds: Rc::new(Cell::new(None)),
            dragging_volume: false,
        }
    }

    pub fn expanded(&self) -> Option<Dropdown> {
        self.expanded
    }

    pub fn toggle_dropdown(&mut self, dropdown: Dropdown) {
        self.expanded = match self.expanded == Some(dropdown) {
            true => None,
            false => Some(dropdown),
        };
    }

    pub fn is_dragging_volume(&self) -> bool {
        self.dragging_volume
    }
}

pub(crate) fn volume_percent_at(x: f32, left: f32, width: f32) -> u8 {
    if width <= 0.0 {
        return 0;
    }
    let ratio = ((x - left) / width).clamp(0.0, 1.0);
    (ratio * 100.0).round() as u8
}

pub(crate) fn clean_url(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed| tracking::stripped(&parsed))
        .map_or_else(|| url.to_owned(), |clean| clean.to_string())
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
    RenameFolder(FolderId),
    DeleteFolder(FolderId),
    RenameSpace(SpaceId),
    RethemeSpace(SpaceId, &'static str),
    MoveSpace(SpaceId, Direction),
    DeleteSpace(SpaceId),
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

struct DropdownRow {
    kind: Dropdown,
    icon: Icon,
    label: SharedString,
    children: Vec<Entry>,
}

struct SplitRow {
    kind: Dropdown,
    primary: Entry,
    children: Vec<Entry>,
}

enum MenuRow {
    Entry(Entry),
    Volume(TabId),
    Dropdown(DropdownRow),
    Split(SplitRow),
}

struct Group {
    heading: Option<&'static str>,
    rows: Vec<MenuRow>,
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
        rows: entries.into_iter().map(MenuRow::Entry).collect(),
    }
}

fn rows_group(rows: Vec<MenuRow>) -> Group {
    Group {
        heading: None,
        rows,
    }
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
    fn pin_entry(&self, id: TabId, section: Section) -> Entry {
        let (label, target) = match section {
            Section::Pinned => (self.text(Text::UnpinTab), Section::Today),
            Section::Today => (self.text(Text::PinTab), Section::Pinned),
        };
        entry(Icon::Pin, label, Action::Move(id, target))
    }

    fn favorite_entry(&self, id: TabId, favorited: bool) -> Entry {
        let label = match favorited {
            true => self.text(Text::RemoveFromFavorites),
            false => self.text(Text::AddToFavorites),
        };
        entry(Icon::Star, label, Action::ToggleFavorite(id))
    }

    fn sound_entry(&self, id: TabId, muted: bool) -> Entry {
        let (icon, label) = match muted {
            true => (Icon::Volume, self.text(Text::UnmuteTab)),
            false => (Icon::VolumeMuted, self.text(Text::MuteTab)),
        };
        entry(icon, label, Action::ToggleSound(id))
    }

    fn split_entry(&self, action: Action) -> Entry {
        entry(Icon::Columns2, self.text(Text::OpenInSplitView), action)
    }

    fn copy_entry(&self, url: &str) -> Entry {
        entry(
            Icon::Link,
            self.text(Text::CopyUrl),
            Action::Copy(url.to_owned()),
        )
    }

    fn clean_copy_entry(&self, url: &str) -> Option<Entry> {
        let parsed = Url::parse(url).ok()?;
        let clean = tracking::stripped(&parsed)?;
        Some(entry(
            Icon::Shield,
            self.text(Text::CopyCleanUrl),
            Action::Copy(clean.to_string()),
        ))
    }
    pub(super) fn context_menu_opener(
        &self,
        target: Target,
        cx: &mut Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |browser, event: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            browser.popover = Some(Popover::Context(Menu::new(target, event.position)));
            cx.notify();
        })
    }

    fn split_action(&self, id: TabId) -> Option<Action> {
        match self.current().active == Some(id) {
            true => (!self.split_active()).then_some(Action::SplitActive),
            false => self.partner(id).map(Action::Split),
        }
    }

    fn space_entries(&self, item: Item) -> Vec<Entry> {
        let current = self.current().id;
        self.store
            .session
            .spaces
            .iter()
            .filter(|space| space.id != current)
            .map(|space| {
                let action = Action::MoveItemToSpace(item, space.id);
                entry(theme(space).icon, space.name.clone(), action)
            })
            .collect()
    }

    fn space_group(&self, item: Item) -> Group {
        Group {
            heading: Some(self.text(Text::MoveToSpace)),
            rows: self
                .space_entries(item)
                .into_iter()
                .map(MenuRow::Entry)
                .collect(),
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
        let primary = entry(Icon::X, self.text(Text::CloseTab), Action::Close(id));
        let children: Vec<Entry> = [
            has_others.then(|| {
                entry(
                    Icon::X,
                    self.text(Text::CloseOtherTabs),
                    Action::CloseOthers(id),
                )
            }),
            has_below.then(|| {
                entry(
                    Icon::X,
                    self.text(Text::CloseTabsBelow),
                    Action::CloseBelow(id),
                )
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        let row = match children.is_empty() {
            true => MenuRow::Entry(primary),
            false => MenuRow::Split(SplitRow {
                kind: Dropdown::CloseTab,
                primary,
                children,
            }),
        };
        rows_group(vec![row])
    }

    fn tab_groups(&self, id: TabId, cx: &App) -> Vec<Group> {
        let space = self.current();
        let (Some(tab), Some(section)) = (space.tab(id), space.section(id)) else {
            return Vec::new();
        };
        let favorited = space.favorites.iter().any(|link| link.url == tab.url());
        let arrange = [
            Some(MenuRow::Entry(entry(
                Icon::RotateCw,
                self.text(Text::ReloadTab),
                Action::ReloadTab(id),
            ))),
            Some(MenuRow::Entry(self.pin_entry(id, section))),
            Some(MenuRow::Entry(self.favorite_entry(id, favorited))),
            Some(MenuRow::Entry(entry(
                Icon::Copy,
                self.text(Text::DuplicateTab),
                Action::Duplicate(id),
            ))),
            self.split_action(id)
                .map(|action| MenuRow::Entry(self.split_entry(action))),
            Some(MenuRow::Volume(id)),
            self.can_sleep(id, cx).then(|| {
                MenuRow::Entry(entry(
                    Icon::Moon,
                    self.text(Text::SleepTab),
                    Action::SleepTab(id),
                ))
            }),
        ];
        let move_to_space = self.space_entries(Item::Tab(id));
        let space_row = (!move_to_space.is_empty()).then(|| {
            rows_group(vec![MenuRow::Dropdown(DropdownRow {
                kind: Dropdown::MoveToSpace,
                icon: Icon::Layers,
                label: self.text(Text::MoveToSpace).into(),
                children: move_to_space,
            })])
        });
        let copy_row = rows_group(vec![MenuRow::Split(SplitRow {
            kind: Dropdown::CopyUrl,
            primary: self.copy_entry(tab.url()),
            children: vec![entry(
                Icon::Shield,
                self.text(Text::CopyCleanUrl),
                Action::Copy(clean_url(tab.url())),
            )],
        })]);
        let mut groups = vec![rows_group(arrange.into_iter().flatten().collect())];
        if let Some(space_row) = space_row {
            groups.push(space_row);
        }
        groups.push(copy_row);
        groups.push(self.tab_close_group(id, section));
        groups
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
                self.text(Text::OpenInNewTab),
                Action::OpenFavorite(index),
            )),
            Some(self.split_entry(Action::Split(Partner::Page(page)))),
            Some(self.copy_entry(&link.url)),
            self.clean_copy_entry(&link.url),
        ];
        vec![
            group(primary.into_iter().flatten().collect()),
            group(vec![
                entry(
                    Icon::Pencil,
                    self.text(Text::EditBookmark),
                    Action::EditFavorite(index),
                ),
                entry(
                    Icon::Star,
                    self.text(Text::RemoveFromFavorites),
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
            true => (Icon::FolderOpen, self.text(Text::ExpandFolder)),
            false => (Icon::Folder, self.text(Text::CollapseFolder)),
        };
        vec![
            group(vec![
                entry(icon, label, Action::ToggleFolder(id)),
                entry(
                    Icon::Pencil,
                    self.text(Text::RenameFolder),
                    Action::RenameFolder(id),
                ),
            ]),
            self.space_group(Item::Folder(id)),
            group(vec![entry(
                Icon::Trash,
                self.text(Text::DeleteFolder),
                Action::DeleteFolder(id),
            )]),
        ]
    }

    fn space_theme_group(&self, space: &Space) -> Group {
        let rows = THEMES
            .iter()
            .map(|item| {
                let icon = match item.name == space.theme {
                    true => Icon::Check,
                    false => item.icon,
                };
                MenuRow::Entry(entry(
                    icon,
                    item.name,
                    Action::RethemeSpace(space.id, item.name),
                ))
            })
            .collect();
        Group {
            heading: Some(self.text(Text::SpaceIcon)),
            rows,
        }
    }

    fn profile_group(&self, space: &Space) -> Group {
        let rows = self
            .named_profiles()
            .into_iter()
            .map(|profile| {
                let icon = match profile.id == space.profile {
                    true => Icon::Check,
                    false => Icon::User,
                };
                let label = profile.name().to_owned();
                MenuRow::Entry(entry(
                    icon,
                    label,
                    Action::AssignProfile(space.id, profile.id),
                ))
            })
            .collect();
        Group {
            heading: Some(self.text(Text::Profile)),
            rows,
        }
    }

    fn space_groups(&self, id: SpaceId) -> Vec<Group> {
        let Some(index) = self
            .store
            .session
            .spaces
            .iter()
            .position(|space| space.id == id)
        else {
            return Vec::new();
        };
        let space = &self.store.session.spaces[index];
        let count = self.store.session.spaces.len();
        let private = self.store.role().private();
        let can_archive = self.current().id == id && !space.today.is_empty();
        let actions = [
            Some(entry(
                Icon::Plus,
                self.text(Text::NewTab),
                Action::NewTabInSpace(id),
            )),
            Some(entry(
                Icon::Pencil,
                self.text(Text::RenameSpace),
                Action::RenameSpace(id),
            )),
            (index > 0).then(|| {
                entry(
                    Icon::ChevronLeft,
                    self.text(Text::MoveSpaceLeft),
                    Action::MoveSpace(id, Direction::Backward),
                )
            }),
            (index + 1 < count).then(|| {
                entry(
                    Icon::ChevronRight,
                    self.text(Text::MoveSpaceRight),
                    Action::MoveSpace(id, Direction::Forward),
                )
            }),
            (!private).then(|| entry(Icon::Layers, self.text(Text::NewSpace), Action::NewSpace)),
            can_archive.then(|| {
                entry(
                    Icon::Archive,
                    self.text(Text::ArchiveTodaysTabs),
                    Action::ArchiveToday,
                )
            }),
        ];
        let mut groups = vec![
            group(actions.into_iter().flatten().collect()),
            self.space_theme_group(space),
        ];
        if !private {
            groups.push(self.profile_group(space));
            groups.push(group(vec![entry(
                Icon::Settings,
                self.text(Text::ManageProfiles),
                Action::ManageProfiles,
            )]));
        }
        if count > 1 {
            groups.push(group(vec![entry(
                Icon::Trash,
                self.text(Text::DeleteSpace),
                Action::DeleteSpace(id),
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
                selected.then(|| entry(Icon::Copy, self.text(Text::Cut), Action::AddressCut)),
                selected.then(|| entry(Icon::Copy, self.text(Text::Copy), Action::AddressCopy)),
                clip.as_ref().map(|_| {
                    entry(
                        Icon::Clipboard,
                        self.text(Text::Paste),
                        Action::AddressPaste,
                    )
                }),
                clip.map(|text| {
                    entry(
                        Icon::ArrowRight,
                        self.text(Text::PasteAndGo),
                        Action::PasteAndGo(text),
                    )
                }),
            ];
            let select = (!field.is_empty()).then(|| {
                entry(
                    Icon::Check,
                    self.text(Text::SelectAll),
                    Action::AddressSelectAll,
                )
            });
            return vec![
                group(edit.into_iter().flatten().collect()),
                group(select.into_iter().collect()),
            ];
        }
        let url = self
            .active_view()
            .and_then(|view| view.read(cx).url().map(Url::to_string));
        let address = [
            url.as_deref().map(|url| self.copy_entry(url)),
            url.as_deref().and_then(|url| self.clean_copy_entry(url)),
            clip.map(|text| {
                entry(
                    Icon::ArrowRight,
                    self.text(Text::PasteAndGo),
                    Action::PasteAndGo(text),
                )
            }),
            Some(entry(
                Icon::Pencil,
                self.text(Text::EditAddress),
                Action::AddressEdit,
            )),
        ];
        let page = match url.is_some() {
            true => vec![
                entry(
                    Icon::RotateCw,
                    self.text(Text::Reload),
                    Action::ReloadActive,
                ),
                entry(
                    Icon::RotateCw,
                    self.text(Text::HardReload),
                    Action::HardReloadActive,
                ),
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
            back.then(|| entry(Icon::ArrowLeft, self.text(Text::Back), Action::GoBack)),
            forward.then(|| {
                entry(
                    Icon::ArrowRight,
                    self.text(Text::Forward),
                    Action::GoForward,
                )
            }),
            has_page.then(|| {
                entry(
                    Icon::RotateCw,
                    self.text(Text::Reload),
                    Action::ReloadActive,
                )
            }),
            has_page.then(|| {
                entry(
                    Icon::RotateCw,
                    self.text(Text::HardReload),
                    Action::HardReloadActive,
                )
            }),
            self.current().active.map(|id| {
                entry(
                    Icon::Copy,
                    self.text(Text::DuplicateTab),
                    Action::Duplicate(id),
                )
            }),
        ];
        vec![
            group(nav.into_iter().flatten().collect()),
            group(vec![entry(
                Icon::History,
                self.text(Text::History),
                Action::ShowHistory,
            )]),
        ]
    }

    fn media_groups(&self, tab: TabId, cx: &App) -> Vec<Group> {
        let Some(playback) = self.media_playback(tab, cx) else {
            return Vec::new();
        };
        let (play_icon, play_label) = match playback {
            Playback::Playing => (Icon::Pause, self.text(Text::Pause)),
            Playback::Paused => (Icon::Play, self.text(Text::Play)),
        };
        let controls = [
            Some(entry(
                Icon::ExternalLink,
                self.text(Text::FocusPlayingTab),
                Action::FocusTab(tab),
            )),
            Some(entry(
                play_icon,
                play_label,
                Action::MediaControl(tab, Control::Toggle),
            )),
            Some(entry(
                Icon::SkipBack,
                self.text(Text::PreviousTrack),
                Action::MediaControl(tab, Control::Previous),
            )),
            Some(entry(
                Icon::SkipForward,
                self.text(Text::NextTrack),
                Action::MediaControl(tab, Control::Next),
            )),
            self.muted(tab, cx)
                .map(|muted| self.sound_entry(tab, muted)),
        ];
        let url = self.media_url(tab, cx);
        let extra = [
            url.as_deref().map(|url| self.copy_entry(url)),
            (playback == Playback::Paused).then(|| {
                entry(
                    Icon::X,
                    self.text(Text::DismissPlayer),
                    Action::DismissMedia,
                )
            }),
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
            (!self.closed.is_empty()).then(|| {
                entry(
                    Icon::History,
                    self.text(Text::ReopenClosedTab),
                    Action::ReopenClosed,
                )
            }),
            (!private).then(|| entry(Icon::Layers, self.text(Text::NewSpace), Action::NewSpace)),
            has_today.then(|| {
                entry(
                    Icon::Archive,
                    self.text(Text::ArchiveTodaysTabs),
                    Action::ArchiveToday,
                )
            }),
        ];
        vec![
            group(tabs.into_iter().flatten().collect()),
            group(vec![entry(
                Icon::PanelLeftClose,
                self.text(Text::HideSidebar),
                Action::ToggleSidebar,
            )]),
        ]
    }

    fn downloads_groups(&self, cx: &App) -> Vec<Group> {
        let finished = self.downloads.read(cx).finished();
        let entries = [
            Some(entry(
                Icon::Download,
                self.text(Text::ShowDownloads),
                Action::ShowDownloads,
            )),
            finished.then(|| {
                entry(
                    Icon::Trash,
                    self.text(Text::ClearFinished),
                    Action::ClearDownloads,
                )
            }),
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
            .filter(|group| !group.rows.is_empty())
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
            Action::RenameFolder(id) => self.start_rename(RenameTarget::Folder(id), window, cx),
            Action::DeleteFolder(id) => self.delete_folder(id, cx),
            Action::RenameSpace(id) => self.start_rename(RenameTarget::Space(id), window, cx),
            Action::RethemeSpace(id, theme_name) => self.retheme_space(id, theme_name, cx),
            Action::MoveSpace(id, direction) => self.move_space(id, direction, cx),
            Action::DeleteSpace(id) => self.delete_space(id, cx),
            Action::AssignProfile(space, profile) => self.assign_profile(space, &profile, cx),
            Action::ManageProfiles => self.show_settings(SettingsSection::General, cx),
            Action::NewTabInSpace(space) => {
                self.switch_space(space, cx);
                self.new_tab(&NewTab, window, cx);
            }
            Action::NewSpace => self.new_space(cx),
            Action::ArchiveToday => self.clear_today(cx),
            Action::Copy(url) => {
                let current = self
                    .active_view()
                    .and_then(|view| view.read(cx).url())
                    .is_some_and(|active| active.as_str() == url);
                cx.write_to_clipboard(ClipboardItem::new_string(url));
                let label = match current {
                    true => Text::CopiedCurrentUrl,
                    false => Text::CopiedUrl,
                };
                self.show_notice(self.text(label).to_owned(), cx);
            }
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

    fn toggle_context_dropdown(&mut self, dropdown: Dropdown, cx: &mut Context<Self>) {
        if let Some(Popover::Context(menu)) = &mut self.popover {
            menu.toggle_dropdown(dropdown);
            cx.notify();
        }
    }

    fn update_context_volume_at(&mut self, x: Pixels, persist: bool, cx: &mut Context<Self>) {
        let Some(Popover::Context(menu)) = &self.popover else {
            return;
        };
        let Target::Tab(tab_id) = menu.target else {
            return;
        };
        let Some(bounds) = menu.volume_bounds.get() else {
            return;
        };
        let percent = volume_percent_at(
            f32::from(x),
            f32::from(bounds.origin.x),
            f32::from(bounds.size.width),
        );
        self.set_tab_volume(tab_id, percent, persist, cx);
    }

    pub(super) fn drag_context_volume(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dragging = matches!(
            &self.popover,
            Some(Popover::Context(menu)) if menu.dragging_volume
        );
        if dragging {
            self.update_context_volume_at(event.position.x, false, cx);
        }
    }

    pub(super) fn release_context_volume(
        &mut self,
        _: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(Popover::Context(menu)) = &mut self.popover
            && menu.dragging_volume
        {
            menu.dragging_volume = false;
            self.save_session();
            cx.notify();
        }
    }

    fn entry(
        &self,
        id: (&'static str, usize),
        entry: Entry,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = self.colors();
        let hover = colors.overlay;
        let action = entry.action;
        line(entry.icon, entry.label, colors)
            .id(id)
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

    fn dropdown_panel(&self, entries: Vec<Entry>, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let items = entries
            .into_iter()
            .enumerate()
            .map(|(index, entry)| self.entry(("context-menu-sub", index), entry, cx));
        div()
            .mt_1()
            .p_1()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(colors.canvas))
            .border_1()
            .border_color(rgba(colors.line))
            .flex()
            .flex_col()
            .children(items)
    }

    fn volume_row(&self, id: TabId, menu: &Menu, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let volume = self.tab_volume(id, cx);
        let muted = volume.is_muted();
        let effective = volume.effective();
        let fraction = volume.gain();
        let hover = colors.overlay;
        let icon = match muted {
            true => Icon::VolumeMuted,
            false => Icon::Volume,
        };
        let icon_color = match muted {
            true => colors.muted,
            false => colors.text,
        };
        let speaker = div()
            .id("context-menu-volume-mute")
            .w(px(VOLUME_BUTTON_PX))
            .h(px(VOLUME_BUTTON_PX))
            .rounded(px(INNER_CORNER_PX))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(muted, |button| button.bg(rgba(colors.overlay)))
            .hover(move |button| button.bg(rgba(hover)))
            .child(icon.tinted(rgba(icon_color)).size(px(VOLUME_ICON_PX)))
            .on_click(cx.listener(move |browser, _, _, cx| {
                cx.stop_propagation();
                browser.toggle_sound(id, cx);
            }));

        let bounds_slot = Rc::clone(&menu.volume_bounds);
        let measure = canvas(
            move |bounds, _, _| bounds_slot.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let thumb_color = match muted {
            true => colors.muted,
            false => colors.text,
        };
        let slider = div()
            .id("context-menu-volume-slider")
            .relative()
            .flex_1()
            .h(px(VOLUME_TRACK_HIT_PX))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |browser, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if let Some(Popover::Context(menu)) = &mut browser.popover {
                        menu.dragging_volume = true;
                    }
                    browser.update_context_volume_at(event.position.x, false, cx);
                }),
            )
            .child(measure)
            .child(
                div()
                    .w_full()
                    .h(px(VOLUME_TRACK_HEIGHT_PX))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(tint(colors.text, VOLUME_TRACK_ALPHA))
                    .child(
                        div()
                            .h_full()
                            .w(relative(fraction))
                            .rounded_full()
                            .bg(rgba(colors.text)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top(px((VOLUME_TRACK_HIT_PX - VOLUME_THUMB_PX) / 2.0))
                    .left(relative(fraction))
                    .ml(px(-VOLUME_THUMB_PX / 2.0))
                    .w(px(VOLUME_THUMB_PX))
                    .h(px(VOLUME_THUMB_PX))
                    .rounded_full()
                    .bg(rgba(thumb_color))
                    .border_1()
                    .border_color(rgba(colors.surface)),
            );

        let percent = div()
            .min_w(px(VOLUME_PERCENT_WIDTH_PX))
            .flex()
            .justify_end()
            .text_xs()
            .text_color(rgba(icon_color))
            .child(format!("{effective}%"));

        div()
            .h(px(ROW_HEIGHT_PX))
            .pl_1()
            .pr_2()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(tint(colors.text, VOLUME_ROW_ALPHA))
            .flex()
            .items_center()
            .gap_1p5()
            .child(speaker)
            .child(slider)
            .child(percent)
    }

    fn dropdown_row(
        &self,
        index: usize,
        row: DropdownRow,
        expanded: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let DropdownRow {
            kind,
            icon,
            label,
            children,
        } = row;
        let colors = self.colors();
        let hover = colors.overlay;
        let chevron = match expanded {
            true => Icon::ChevronUp,
            false => Icon::ChevronDown,
        };
        let chevron_color = match expanded {
            true => colors.text,
            false => colors.muted,
        };
        let header = line(icon, label, colors)
            .id(("context-menu-dropdown", index))
            .cursor_pointer()
            .when(expanded, |row| row.bg(rgba(colors.raised)))
            .hover(move |row| row.bg(rgba(hover)))
            .child(
                chevron
                    .tinted(rgba(chevron_color))
                    .size(px(CHEVRON_ICON_PX)),
            )
            .on_click(cx.listener(move |browser, _, _, cx| {
                cx.stop_propagation();
                browser.toggle_context_dropdown(kind, cx);
            }));
        div()
            .flex()
            .flex_col()
            .child(header)
            .when(expanded, |container| {
                container.child(self.dropdown_panel(children, cx))
            })
    }

    fn split_row(
        &self,
        index: usize,
        row: SplitRow,
        expanded: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let SplitRow {
            kind,
            primary,
            children,
        } = row;
        let colors = self.colors();
        let hover = colors.overlay;
        let action = primary.action;
        let main = line(primary.icon, primary.label, colors)
            .id(("context-menu-split-main", index))
            .flex_1()
            .min_w_0()
            .rounded_r_none()
            .cursor_pointer()
            .hover(move |row| row.bg(rgba(hover)))
            .on_click(cx.listener(move |browser, _, window, cx| {
                browser.dismiss_popover(window, cx);
                browser.perform(action.clone(), window, cx);
            }));
        let sep = div()
            .w(px(1.0))
            .h(px(SPLIT_DIVIDER_HEIGHT_PX))
            .bg(rgba(colors.line))
            .flex_none();
        let chevron = match expanded {
            true => Icon::ChevronUp,
            false => Icon::ChevronDown,
        };
        let chevron_color = match expanded {
            true => colors.text,
            false => colors.muted,
        };
        let toggle = div()
            .id(("context-menu-split-toggle", index))
            .w(px(SPLIT_TOGGLE_WIDTH_PX))
            .h(px(ROW_HEIGHT_PX))
            .flex()
            .items_center()
            .justify_center()
            .rounded_r(px(CONTROL_CORNER_PX))
            .cursor_pointer()
            .when(expanded, |btn| btn.bg(rgba(colors.raised)))
            .hover(move |btn| btn.bg(rgba(hover)))
            .child(
                chevron
                    .tinted(rgba(chevron_color))
                    .size(px(CHEVRON_ICON_PX)),
            )
            .on_click(cx.listener(move |browser, _, _, cx| {
                cx.stop_propagation();
                browser.toggle_context_dropdown(kind, cx);
            }));
        let header = div()
            .h(px(ROW_HEIGHT_PX))
            .rounded(px(CONTROL_CORNER_PX))
            .flex()
            .items_center()
            .child(main)
            .child(sep)
            .child(toggle);
        div()
            .flex()
            .flex_col()
            .child(header)
            .when(expanded, |container| {
                container.child(self.dropdown_panel(children, cx))
            })
    }

    fn menu_row(
        &self,
        index: usize,
        row: MenuRow,
        menu: &Menu,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match row {
            MenuRow::Entry(entry) => self
                .entry(("context-menu-entry", index), entry, cx)
                .into_any_element(),
            MenuRow::Volume(id) => self.volume_row(id, menu, cx).into_any_element(),
            MenuRow::Dropdown(row) => {
                let expanded = menu.expanded() == Some(row.kind);
                self.dropdown_row(index, row, expanded, cx)
                    .into_any_element()
            }
            MenuRow::Split(row) => {
                let expanded = menu.expanded() == Some(row.kind);
                self.split_row(index, row, expanded, cx).into_any_element()
            }
        }
    }

    fn group(
        &self,
        position: usize,
        group: Group,
        menu: &Menu,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = self.colors();
        let rows = group
            .rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| self.menu_row(index, row, menu, cx));
        div()
            .id(("context-menu-group", position))
            .flex()
            .flex_col()
            .children(group.heading.map(|label| heading(label, colors).pb_1()))
            .children(rows)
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
        let sections: Vec<_> = groups
            .into_iter()
            .enumerate()
            .flat_map(|(position, group)| {
                let divider = (position > 0).then(|| divider(colors).into_any_element());
                let group = self.group(position, group, menu, cx).into_any_element();
                divider.into_iter().chain([group])
            })
            .collect();
        let card = card(colors)
            .on_mouse_up(MouseButton::Left, cx.listener(Self::release_context_volume))
            .children(sections);
        Some(
            anchored()
                .position(menu.position)
                .snap_to_window_with_margin(px(WINDOW_MARGIN_PX))
                .child(self.cutouts.see_through(PANEL_CORNER_PX).child(card)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdowns_toggle_and_auto_collapse_previous() {
        let mut menu = Menu::new(Target::Tab(TabId(1)), Point::default());
        assert_eq!(menu.expanded(), None);

        menu.toggle_dropdown(Dropdown::MoveToSpace);
        assert_eq!(menu.expanded(), Some(Dropdown::MoveToSpace));

        menu.toggle_dropdown(Dropdown::CopyUrl);
        assert_eq!(menu.expanded(), Some(Dropdown::CopyUrl));

        menu.toggle_dropdown(Dropdown::CloseTab);
        assert_eq!(menu.expanded(), Some(Dropdown::CloseTab));

        menu.toggle_dropdown(Dropdown::CloseTab);
        assert_eq!(menu.expanded(), None);
    }

    #[test]
    fn volume_slider_maps_pointer_coordinates_and_clamps() {
        assert_eq!(volume_percent_at(10.0, 10.0, 100.0), 0);
        assert_eq!(volume_percent_at(85.0, 10.0, 100.0), 75);
        assert_eq!(volume_percent_at(110.0, 10.0, 100.0), 100);
        assert_eq!(volume_percent_at(-50.0, 10.0, 100.0), 0);
        assert_eq!(volume_percent_at(250.0, 10.0, 100.0), 100);
        assert_eq!(volume_percent_at(50.0, 10.0, 0.0), 0);
    }

    #[test]
    fn clean_url_strips_tracking_params_and_preserves_clean_urls() {
        let dirty = "https://example.com/watch?v=abc123&utm_source=twitter&fbclid=xyz";
        assert_eq!(clean_url(dirty), "https://example.com/watch?v=abc123");

        let already_clean = "https://example.com/articles/rust";
        assert_eq!(clean_url(already_clean), already_clean);
    }
}
