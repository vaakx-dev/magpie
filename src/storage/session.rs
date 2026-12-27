mod favorites;
mod migration;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    arrange::Item,
    clock::Epoch,
    profile::{ProfileId, Profiles},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TabId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SpaceId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FolderId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Pinned,
    Today,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Index(usize),
    Last,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pane {
    pub url: String,
    pub title: String,
}

fn default_volume() -> u8 {
    crate::webview::DEFAULT_VOLUME_PERCENT
}

fn is_default_volume(volume: &u8) -> bool {
    *volume == default_volume()
}

#[derive(Deserialize)]
struct UncheckedTab {
    id: TabId,
    #[serde(default)]
    name: Option<String>,
    pinned_url: Option<String>,
    panes: Vec<Pane>,
    focused: usize,
    last_active: Epoch,
    #[serde(default)]
    keep_loaded: bool,
    #[serde(default = "default_volume")]
    volume: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedTab")]
pub struct Tab {
    pub id: TabId,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pinned_url: Option<String>,
    panes: Vec<Pane>,
    focused: usize,
    pub last_active: Epoch,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep_loaded: bool,
    #[serde(default = "default_volume", skip_serializing_if = "is_default_volume")]
    volume: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Folder {
    pub id: FolderId,
    pub name: String,
    pub collapsed: bool,
    pub items: Vec<Pinned>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Pinned {
    Tab(#[serde(deserialize_with = "deserialize_pin")] Tab),
    Folder(Folder),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpaceTheme {
    #[default]
    Monochrome,
    Solid([u8; 3]),
    Gradient([u8; 3], [u8; 3]),
}

impl SpaceTheme {
    fn monochrome(&self) -> bool {
        *self == Self::Monochrome
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Space {
    pub id: SpaceId,
    pub name: String,
    pub theme: String,
    #[serde(default, skip_serializing_if = "SpaceTheme::monochrome")]
    pub color_theme: SpaceTheme,
    #[serde(default, skip_serializing_if = "ProfileId::built_in")]
    pub profile: ProfileId,
    pub pinned: Vec<Pinned>,
    pub today: Vec<Tab>,
    pub active: Option<TabId>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "migration::StoredSession")]
pub struct Session {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub favorites: BTreeMap<ProfileId, Vec<Tab>>,
    pub spaces: Vec<Space>,
    pub active: Option<SpaceId>,
}

fn deserialize_pin<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Tab, D::Error> {
    let mut tab = Tab::deserialize(input)?;
    tab.set_pinned(true);
    Ok(tab)
}

impl Pinned {
    pub fn tab(mut tab: Tab) -> Self {
        tab.set_pinned(true);
        Self::Tab(tab)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum FavoriteEdit {
    Updated,
    Navigate(TabId, url::Url),
}

pub enum Close {
    Return(url::Url),
    Leave,
    Remove(Tab),
}

fn trimmed(name: &str) -> Option<&str> {
    Some(name.trim()).filter(|name| !name.is_empty())
}

fn rename(current: &mut String, name: &str) -> bool {
    match trimmed(name) {
        Some(name) if name != current => {
            *current = name.to_owned();
            true
        }
        _ => false,
    }
}

impl TryFrom<UncheckedTab> for Tab {
    type Error = &'static str;

    fn try_from(unchecked: UncheckedTab) -> Result<Self, Self::Error> {
        if unchecked.focused >= unchecked.panes.len() {
            return Err("focused pane is out of range");
        }
        Ok(Self {
            id: unchecked.id,
            name: unchecked.name,
            pinned_url: unchecked.pinned_url,
            panes: unchecked.panes,
            focused: unchecked.focused,
            last_active: unchecked.last_active,
            keep_loaded: unchecked.keep_loaded,
            volume: unchecked.volume.min(100),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaneSide {
    Left,
    Right,
}

impl PaneSide {
    pub fn index(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }
}

impl Tab {
    fn detached(parent: Option<&Tab>, id: TabId, pane: Pane, now: Epoch) -> Self {
        let mut tab = Tab::new(id, pane, now);
        if let Some(parent) = parent {
            tab.set_volume(parent.volume());
            tab.keep_loaded = parent.keep_loaded;
        }
        tab
    }

    pub fn new(id: TabId, pane: Pane, last_active: Epoch) -> Self {
        Self {
            id,
            name: None,
            pinned_url: None,
            panes: vec![pane],
            focused: 0,
            last_active,
            keep_loaded: false,
            volume: default_volume(),
        }
    }

    pub(super) fn set_pinned(&mut self, pinned: bool) {
        if !pinned {
            self.pinned_url = None;
        } else if self.pinned_url.is_none() {
            self.pinned_url = Some(self.url().to_owned());
        }
    }

    pub fn pinned_url(&self) -> Option<&str> {
        self.pinned_url.as_deref()
    }

    pub fn root_url(&self) -> &str {
        self.pinned_url().unwrap_or_else(|| self.url())
    }

    pub fn return_url(&self) -> Option<&str> {
        let root = self.pinned_url()?;
        if root == self.url() || url::Url::parse(root).ok()?.as_str() == self.url() {
            return None;
        }
        Some(root)
    }

    pub fn reset_to_pin(&mut self) -> Option<url::Url> {
        let url = url::Url::parse(self.return_url()?).ok()?;
        let pane = self.panes.get_mut(self.focused)?;
        pane.url = url.to_string();
        pane.title.clear();
        Some(url)
    }

    pub fn volume(&self) -> u8 {
        self.volume
    }

    pub fn set_volume(&mut self, percent: u8) {
        self.volume = percent.min(100);
    }

    pub fn panes(&self) -> &[Pane] {
        &self.panes
    }

    pub fn focused(&self) -> &Pane {
        &self.panes[self.focused]
    }

    pub fn split_focus(&self) -> Option<usize> {
        (self.panes.len() > 1).then_some(self.focused)
    }

    pub fn focused_index(&self) -> usize {
        self.focused
    }

    pub fn pane(&self, index: usize) -> Option<&Pane> {
        self.panes.get(index)
    }

    pub fn pane_mut(&mut self, index: usize) -> Option<&mut Pane> {
        self.panes.get_mut(index)
    }

    fn detach(&mut self, index: usize) -> Option<Pane> {
        if self.panes.len() < 2 || index >= self.panes.len() {
            return None;
        }
        self.focused = 0;
        Some(self.panes.remove(index))
    }

    pub fn url(&self) -> &str {
        &self.focused().url
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn title(&self) -> &str {
        self.name().unwrap_or(&self.focused().title)
    }

    pub fn rename(&mut self, name: &str) -> bool {
        let name = trimmed(name).map(str::to_owned);
        let changed = self.name != name;
        self.name = name;
        changed
    }

    pub fn duplicate(&self, id: TabId, now: Epoch) -> Self {
        Self {
            id,
            last_active: now,
            pinned_url: None,
            ..self.clone()
        }
    }

    pub fn place_pane(&mut self, side: PaneSide, pane: Pane) -> Option<Pane> {
        let index = side.index();
        self.focused = index;
        if self.panes.len() == 1 {
            self.panes.insert(index, pane);
            return None;
        }
        Some(std::mem::replace(&mut self.panes[index], pane))
    }

    pub fn focus(&mut self, index: usize) -> bool {
        let exists = index < self.panes.len();
        if exists {
            self.focused = index;
        }
        exists
    }

    pub fn swap_panes(&mut self) -> bool {
        if self.panes.len() != 2 {
            return false;
        }
        self.panes.swap(0, 1);
        self.focused = 1 - self.focused;
        true
    }
}

impl Folder {
    pub fn new(id: FolderId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            collapsed: false,
            items: Vec::new(),
        }
    }
}

fn collect_tabs<'a>(items: &'a [Pinned], tabs: &mut Vec<&'a Tab>) {
    for item in items {
        match item {
            Pinned::Tab(tab) => tabs.push(tab),
            Pinned::Folder(folder) => collect_tabs(&folder.items, tabs),
        }
    }
}

fn shift_pinned_ids(items: &mut [Pinned], offset: u64) {
    for item in items {
        match item {
            Pinned::Tab(tab) => tab.id = tab.id.shifted(offset),
            Pinned::Folder(folder) => shift_pinned_ids(&mut folder.items, offset),
        }
    }
}

fn largest_folder_id(items: &[Pinned]) -> u64 {
    items
        .iter()
        .map(|item| match item {
            Pinned::Folder(folder) => folder.id.0.max(largest_folder_id(&folder.items)),
            Pinned::Tab(_) => 0,
        })
        .max()
        .unwrap_or(0)
}

fn folder_in(items: &[Pinned], id: FolderId) -> Option<&Folder> {
    items.iter().find_map(|item| match item {
        Pinned::Folder(folder) => match folder.id == id {
            true => Some(folder),
            false => folder_in(&folder.items, id),
        },
        Pinned::Tab(_) => None,
    })
}

fn find_folder(items: &mut [Pinned], id: FolderId) -> Option<&mut Folder> {
    items.iter_mut().find_map(|item| match item {
        Pinned::Folder(folder) => match folder.id == id {
            true => Some(folder),
            false => find_folder(&mut folder.items, id),
        },
        Pinned::Tab(_) => None,
    })
}

fn find_tab(items: &mut [Pinned], id: TabId) -> Option<&mut Tab> {
    items.iter_mut().find_map(|item| match item {
        Pinned::Tab(tab) if tab.id == id => Some(tab),
        Pinned::Tab(_) => None,
        Pinned::Folder(folder) => find_tab(&mut folder.items, id),
    })
}

impl TabId {
    fn shifted(self, offset: u64) -> Self {
        Self(self.0 + offset)
    }
}

impl Space {
    fn shift_tab_ids(&mut self, offset: u64) {
        shift_pinned_ids(&mut self.pinned, offset);
        for tab in &mut self.today {
            tab.id = tab.id.shifted(offset);
        }
        self.active = self.active.map(|id| id.shifted(offset));
    }

    pub fn new(id: SpaceId, name: impl Into<String>, theme: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            theme: theme.into(),
            color_theme: SpaceTheme::default(),
            profile: ProfileId::default(),
            pinned: Vec::new(),
            today: Vec::new(),
            active: None,
        }
    }

    pub fn pinned_tabs(&self) -> Vec<&Tab> {
        let mut tabs = Vec::new();
        collect_tabs(&self.pinned, &mut tabs);
        tabs
    }

    pub fn tabs(&self) -> impl Iterator<Item = &Tab> {
        self.pinned_tabs().into_iter().chain(&self.today)
    }

    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs().find(|tab| tab.id == id)
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tab(self.active?)
    }

    pub fn cycled(&self, direction: Direction) -> Option<TabId> {
        self.cycle(self.tabs(), direction)
    }

    fn cycle<'a>(
        &self,
        tabs: impl Iterator<Item = &'a Tab>,
        direction: Direction,
    ) -> Option<TabId> {
        let ids: Vec<TabId> = tabs.map(|tab| tab.id).collect();
        let last = ids.len().checked_sub(1)?;
        let current = ids.iter().position(|id| Some(*id) == self.active);
        let next = match (direction, current) {
            (Direction::Forward, Some(index)) if index == last => 0,
            (Direction::Forward, Some(index)) => index + 1,
            (Direction::Forward, None) => 0,
            (Direction::Backward, Some(0) | None) => last,
            (Direction::Backward, Some(index)) => index - 1,
        };
        Some(ids[next])
    }

    pub fn tab_at(&self, position: Position) -> Option<TabId> {
        Self::at(self.tabs(), position)
    }

    fn at<'a>(mut tabs: impl Iterator<Item = &'a Tab>, position: Position) -> Option<TabId> {
        let tab = match position {
            Position::Index(index) => tabs.nth(index),
            Position::Last => tabs.last(),
        };
        tab.map(|tab| tab.id)
    }

    pub fn section(&self, id: TabId) -> Option<Section> {
        let today = self.today.iter().any(|tab| tab.id == id);
        let pinned = self.pinned_tabs().iter().any(|tab| tab.id == id);
        match (today, pinned) {
            (true, _) => Some(Section::Today),
            (_, true) => Some(Section::Pinned),
            _ => None,
        }
    }

    pub fn remove(&mut self, id: TabId) -> Option<Tab> {
        let (_, entry) = self.take(Item::Tab(id))?;
        entry.into_tab()
    }

    pub fn folder(&self, id: FolderId) -> Option<&Folder> {
        folder_in(&self.pinned, id)
    }

    pub fn folder_mut(&mut self, id: FolderId) -> Option<&mut Folder> {
        find_folder(&mut self.pinned, id)
    }

    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        match self.today.iter_mut().find(|tab| tab.id == id) {
            Some(tab) => Some(tab),
            None => find_tab(&mut self.pinned, id),
        }
    }

    fn neighbor(&self, id: TabId) -> Option<TabId> {
        let index = self.today.iter().position(|tab| tab.id == id);
        let next = index.and_then(|index| self.today.get(index + 1));
        let previous = index
            .and_then(|index| index.checked_sub(1))
            .and_then(|index| self.today.get(index));
        let first_other = self.today.iter().find(|tab| tab.id != id);
        next.or(previous).or(first_other).map(|tab| tab.id)
    }

    pub fn close(&mut self, id: TabId) -> Option<Close> {
        let section = self.section(id)?;
        if section == Section::Pinned
            && let Some(url) = self.tab_mut(id)?.reset_to_pin()
        {
            return Some(Close::Return(url));
        }
        self.leave(id);
        match section {
            Section::Pinned => Some(Close::Leave),
            Section::Today => self.remove(id).map(Close::Remove),
        }
    }

    pub fn leave(&mut self, id: TabId) {
        if self.active == Some(id) {
            self.active = self.neighbor(id);
        }
    }

    pub fn activate(&mut self, id: TabId, now: Epoch) -> bool {
        let Some(tab) = self.tab_mut(id) else {
            return false;
        };
        tab.last_active = now;
        self.active = Some(id);
        true
    }

    pub fn detached_tab(&self, id: TabId, pane: Pane, now: Epoch) -> Tab {
        Tab::detached(self.active_tab(), id, pane, now)
    }

    pub fn remove_pane(&mut self, index: usize, id: TabId, now: Epoch) -> Option<Tab> {
        let pane = self.tab_mut(self.active?)?.detach(index)?;
        Some(self.detached_tab(id, pane, now))
    }

    fn after_active(&self) -> usize {
        self.active
            .and_then(|active| self.today.iter().position(|tab| tab.id == active))
            .map_or(0, |index| index + 1)
    }

    pub fn open(&mut self, mut tab: Tab) {
        tab.set_pinned(false);
        let index = self.after_active();
        self.today.insert(index, tab);
    }

    pub fn reopen(&mut self, mut tab: Tab, now: Epoch) -> SpaceId {
        tab.last_active = now;
        let id = tab.id;
        self.open(tab);
        self.active = Some(id);
        self.id
    }
}

impl Session {
    pub fn space(&self, id: SpaceId) -> Option<&Space> {
        self.spaces.iter().find(|space| space.id == id)
    }

    pub fn space_mut(&mut self, id: SpaceId) -> Option<&mut Space> {
        self.spaces.iter_mut().find(|space| space.id == id)
    }

    pub fn active_space(&self) -> Option<&Space> {
        self.space(self.active?)
    }

    pub fn active_space_mut(&mut self) -> Option<&mut Space> {
        let id = self.active?;
        self.space_mut(id)
    }

    pub fn home(&mut self, preferred: SpaceId) -> Option<&mut Space> {
        let id = self
            .space(preferred)
            .map(|space| space.id)
            .or(self.active)
            .or(self.spaces.first().map(|space| space.id))?;
        self.space_mut(id)
    }

    pub fn assign_profile(&mut self, space: SpaceId, profile: &ProfileId) -> bool {
        let Some(space) = self
            .space_mut(space)
            .filter(|space| &space.profile != profile)
        else {
            return false;
        };
        space.profile = profile.clone();
        space.settle_active();
        true
    }

    fn recover_pin(&mut self, tab: Tab) {
        let pin = Pinned::tab(tab);
        if let Some(space) = self
            .spaces
            .iter_mut()
            .find(|space| space.profile.built_in())
        {
            space.pinned.push(pin);
            return;
        }
        let mut space = Space::new(self.next_space_id(), "Recovered", "Personal");
        space.pinned.push(pin);
        self.spaces.push(space);
    }

    pub fn keep_profiles(&mut self, profiles: &Profiles) -> bool {
        let mut changed = false;
        for space in &mut self.spaces {
            if !profiles.contains(&space.profile) {
                space.profile = ProfileId::default();
                space.settle_active();
                changed = true;
            }
        }
        let missing: Vec<_> = self
            .favorites
            .keys()
            .filter(|id| !profiles.contains(id))
            .cloned()
            .collect();
        for id in missing {
            changed = true;
            let tabs = self.favorites.remove(&id).unwrap_or_default();
            for tab in tabs {
                let favorites = self.favorites.entry(ProfileId::default()).or_default();
                if favorites
                    .iter()
                    .any(|saved| saved.root_url() == tab.root_url())
                {
                    self.recover_pin(tab);
                    continue;
                }
                favorites.push(tab);
            }
        }
        changed
    }

    pub fn next_space_id(&self) -> SpaceId {
        let largest = self.spaces.iter().map(|space| space.id.0).max();
        SpaceId(largest.map_or(1, |id| id + 1))
    }

    pub fn rename_tab(&mut self, id: TabId, name: &str) -> bool {
        self.tab_mut(id).is_some_and(|tab| tab.rename(name))
    }

    pub fn rename_folder(&mut self, id: FolderId, name: &str) -> bool {
        self.spaces
            .iter_mut()
            .find_map(|space| space.folder_mut(id))
            .is_some_and(|folder| rename(&mut folder.name, name))
    }

    pub fn rename_space(&mut self, id: SpaceId, name: &str) -> bool {
        self.space_mut(id)
            .is_some_and(|space| rename(&mut space.name, name))
    }

    pub fn retheme_space(&mut self, id: SpaceId, theme: &str) -> bool {
        self.space_mut(id)
            .is_some_and(|space| rename(&mut space.theme, theme))
    }

    fn neighbor_index(&self, index: usize, direction: Direction) -> Option<usize> {
        match direction {
            Direction::Backward => index.checked_sub(1),
            Direction::Forward => (index + 1 < self.spaces.len()).then_some(index + 1),
        }
    }

    pub fn adjacent_space(&self, direction: Direction) -> Option<SpaceId> {
        let active = self.active?;
        let index = self.spaces.iter().position(|space| space.id == active)?;
        let target = self.neighbor_index(index, direction)?;
        self.spaces.get(target).map(|space| space.id)
    }

    pub fn move_space(&mut self, id: SpaceId, direction: Direction) -> bool {
        let Some(index) = self.spaces.iter().position(|space| space.id == id) else {
            return false;
        };
        let Some(target) = self.neighbor_index(index, direction) else {
            return false;
        };
        self.spaces.swap(index, target);
        true
    }

    pub fn delete_space(&mut self, id: SpaceId) -> Option<Space> {
        if self.spaces.len() <= 1 {
            return None;
        }
        let index = self.spaces.iter().position(|space| space.id == id)?;
        let removed = self.spaces.remove(index);
        if self.active == Some(id) {
            let next = index.min(self.spaces.len() - 1);
            self.active = self.spaces.get(next).map(|space| space.id);
        }
        Some(removed)
    }

    pub fn delete_folder(&mut self, id: FolderId) -> Option<Folder> {
        self.spaces.iter_mut().find_map(|space| {
            let (_, entry) = space.take(Item::Folder(id))?;
            match entry {
                Pinned::Folder(folder) => Some(folder),
                Pinned::Tab(_) => None,
            }
        })
    }

    pub fn shift_tab_ids(&mut self, offset: u64) {
        for tab in self.favorites.values_mut().flatten() {
            tab.id = tab.id.shifted(offset);
        }
        for space in &mut self.spaces {
            space.shift_tab_ids(offset);
        }
    }

    pub fn next_folder_id(&self) -> FolderId {
        let largest = self
            .spaces
            .iter()
            .map(|space| largest_folder_id(&space.pinned))
            .max()
            .unwrap_or(0);
        FolderId(largest + 1)
    }
}

#[cfg(test)]
mod theme_tests {
    use super::*;

    #[test]
    fn space_theme_round_trips_without_changing_legacy_icons_or_default_json() {
        let legacy = serde_json::json!({"spaces": [{"id": 7, "name": "Notes", "theme": "Work", "pinned": [], "today": [], "active": null}], "active": 7});
        let mut session: Session = serde_json::from_value(legacy.clone()).unwrap();
        assert_eq!(session.spaces[0].color_theme, SpaceTheme::Monochrome);
        assert_eq!(serde_json::to_value(&session).unwrap(), legacy);
        for theme in [
            SpaceTheme::Solid([28, 0, 255]),
            SpaceTheme::Gradient([0, 70, 98], [255, 88, 0]),
        ] {
            session.spaces[0].color_theme = theme;
            let json = serde_json::to_string(&session).unwrap();
            let restored: Session = serde_json::from_str(&json).unwrap();
            assert_eq!(restored, session);
            assert_eq!(restored.spaces[0].theme, "Work");
        }
    }
}
