use serde::Deserialize;

use super::session::{FolderId, Pinned, Section, Session, Space, SpaceId, Tab, TabId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum Item {
    Tab(TabId),
    Folder(FolderId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spot {
    Before(Item),
    After(Item),
    Into(FolderId),
    Top(Section),
}

impl Pinned {
    fn is(&self, item: Item) -> bool {
        match (self, item) {
            (Pinned::Tab(tab), Item::Tab(id)) => tab.id == id,
            (Pinned::Folder(folder), Item::Folder(id)) => folder.id == id,
            _ => false,
        }
    }

    pub fn into_tab(self) -> Option<Tab> {
        match self {
            Pinned::Tab(tab) => Some(tab),
            Pinned::Folder(_) => None,
        }
    }
}

fn container(items: &mut Vec<Pinned>, item: Item) -> Option<(&mut Vec<Pinned>, usize)> {
    if let Some(index) = items.iter().position(|entry| entry.is(item)) {
        return Some((items, index));
    }
    items.iter_mut().find_map(|entry| match entry {
        Pinned::Folder(folder) => container(&mut folder.items, item),
        Pinned::Tab(_) => None,
    })
}

fn holds(items: &[Pinned], item: Item) -> bool {
    items.iter().any(|entry| {
        entry.is(item) || matches!(entry, Pinned::Folder(folder) if holds(&folder.items, item))
    })
}

impl Space {
    fn pins(&self, item: Item) -> bool {
        holds(&self.pinned, item)
    }

    fn pins_spot(&self, spot: Spot) -> bool {
        match spot {
            Spot::Before(item) | Spot::After(item) => self.pins(item),
            Spot::Into(folder) => self.pins(Item::Folder(folder)),
            Spot::Top(section) => section == Section::Pinned,
        }
    }

    fn today_index(&self, item: Item) -> Option<usize> {
        match item {
            Item::Tab(id) => self.today.iter().position(|tab| tab.id == id),
            Item::Folder(_) => None,
        }
    }

    pub fn take(&mut self, item: Item) -> Option<(Section, Pinned)> {
        if let Some(index) = self.today_index(item) {
            return Some((Section::Today, Pinned::Tab(self.today.remove(index))));
        }
        let (items, index) = container(&mut self.pinned, item)?;
        Some((Section::Pinned, items.remove(index)))
    }

    fn insert_beside(&mut self, item: Item, entry: Pinned, offset: usize) -> Option<()> {
        match self.today_index(item) {
            Some(index) => self.today.insert(index + offset, entry.into_tab()?),
            None => {
                let (items, index) = container(&mut self.pinned, item)?;
                items.insert(index + offset, entry);
            }
        }
        Some(())
    }

    fn insert(&mut self, mut entry: Pinned, spot: Spot) -> Option<()> {
        if let Pinned::Tab(tab) = &mut entry {
            tab.set_pinned(self.pins_spot(spot));
        }
        match spot {
            Spot::Before(item) => self.insert_beside(item, entry, 0)?,
            Spot::After(item) => self.insert_beside(item, entry, 1)?,
            Spot::Into(folder) => self.folder_mut(folder)?.items.push(entry),
            Spot::Top(Section::Pinned) => self.pinned.insert(0, entry),
            Spot::Top(Section::Today) => self.today.insert(0, entry.into_tab()?),
        }
        Some(())
    }

    fn receive(&mut self, section: Section, entry: Pinned) {
        match (section, entry) {
            (Section::Today, Pinned::Tab(tab)) => self.today.insert(0, tab),
            (_, entry) => self.pinned.push(entry),
        }
    }

    pub(super) fn settle_active(&mut self) {
        if self.active.is_some_and(|id| self.tab(id).is_none()) {
            self.active = self.today.first().map(|tab| tab.id);
        }
    }

    pub fn arrange(&mut self, item: Item, spot: Spot) -> bool {
        let mut arranged = self.clone();
        let placed = arranged
            .take(item)
            .and_then(|(_, entry)| arranged.insert(entry, spot))
            .is_some();
        if placed {
            *self = arranged;
        }
        placed
    }
}

impl Session {
    pub fn favorite_tab(&mut self, id: TabId, slot: usize) -> bool {
        let Some(space) = self.active_space() else {
            return false;
        };
        let Some(tab) = space.tab(id) else {
            return false;
        };
        let favorites = self.favorites_for(space);
        if slot > favorites.len()
            || favorites
                .iter()
                .any(|saved| saved.root_url() == tab.root_url())
        {
            return false;
        }
        let profile = space.profile.clone();
        let Some(mut tab) = self.active_space_mut().and_then(|space| space.remove(id)) else {
            return false;
        };
        tab.set_pinned(true);
        self.favorites.entry(profile).or_default().insert(slot, tab);
        true
    }

    pub fn place_favorite(&mut self, index: usize, spot: Spot) -> bool {
        let Some(space) = self.active_space() else {
            return false;
        };
        let target = space.id;
        let valid = match spot {
            Spot::Top(_) => true,
            Spot::Before(item) | Spot::After(item) => {
                space.today_index(item).is_some() || space.pins(item)
            }
            Spot::Into(folder) => space.folder(folder).is_some(),
        };
        if !valid {
            return false;
        }
        self.take_favorite(target, index)
            .is_some_and(|(space, tab)| space.insert(Pinned::Tab(tab), spot).is_some())
    }

    fn take_favorite(&mut self, target: SpaceId, index: usize) -> Option<(&mut Space, Tab)> {
        let profile = self.space(target)?.profile.clone();
        let favorites = self.favorites.get_mut(&profile)?;
        favorites.get(index)?;
        let tab = favorites.remove(index);
        if favorites.is_empty() {
            self.favorites.remove(&profile);
        }
        for space in &mut self.spaces {
            if space.id != target {
                space.leave(tab.id);
            }
        }
        Some((self.space_mut(target)?, tab))
    }

    pub fn unbookmark(&mut self, target: SpaceId, index: usize) -> bool {
        let Some((space, tab)) = self.take_favorite(target, index) else {
            return false;
        };
        space.open(tab);
        true
    }

    pub fn reorder_favorite(&mut self, from: usize, slot: usize) -> bool {
        let Some(id) = self.active else {
            return false;
        };
        self.reorder(id, from, slot)
    }

    fn reorder(&mut self, id: SpaceId, from: usize, slot: usize) -> bool {
        let Some(space) = self.space(id) else {
            return false;
        };
        let Some(favorites) = self.favorites.get_mut(&space.profile.clone()) else {
            return false;
        };
        if from >= favorites.len() || slot > favorites.len() {
            return false;
        }
        let to = if slot > from { slot - 1 } else { slot };
        if from == to {
            return false;
        }
        let tab = favorites.remove(from);
        favorites.insert(to, tab);
        true
    }

    pub fn move_favorite(&mut self, id: SpaceId, url: &str, slot: usize) -> bool {
        let Some(space) = self.space(id) else {
            return false;
        };
        let favorites = self.favorites_for(space);
        let Some(from) = favorites.iter().position(|tab| tab.root_url() == url) else {
            return false;
        };
        self.reorder(id, from, slot.min(favorites.len()))
    }

    pub fn arrange_pinned(&mut self, item: Item, spot: Spot) -> bool {
        self.spaces
            .iter_mut()
            .find(|space| space.pins(item))
            .is_some_and(|space| space.pins_spot(spot) && space.arrange(item, spot))
    }

    pub fn move_to_space(&mut self, item: Item, to: SpaceId) -> bool {
        let Some(target) = self.spaces.iter().position(|space| space.id == to) else {
            return false;
        };
        let taken = self
            .spaces
            .iter_mut()
            .enumerate()
            .filter(|(index, _)| *index != target)
            .find_map(|(_, space)| {
                let taken = space.take(item)?;
                if let Some(id) = space.active
                    && holds(std::slice::from_ref(&taken.1), Item::Tab(id))
                {
                    space.settle_active();
                }
                Some(taken)
            });
        let Some((section, entry)) = taken else {
            return false;
        };
        self.spaces[target].receive(section, entry);
        true
    }
}
