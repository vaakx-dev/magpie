use super::{
    Close, Direction, Epoch, Link, Pane, Position, ProfileId, Session, Space, SpaceId, Tab, TabId,
    trimmed,
};

impl Tab {
    pub fn favorite(id: TabId, link: Link) -> Self {
        let mut tab = Self::new(
            id,
            Pane {
                url: link.url,
                title: link.title,
            },
            Epoch::default(),
        );
        tab.set_pinned(true);
        tab
    }
}

impl Session {
    pub fn favorites_for(&self, space: &Space) -> &[Tab] {
        self.favorites
            .get(&space.profile)
            .map_or(&[], Vec::as_slice)
    }

    pub fn active_favorites(&self) -> &[Tab] {
        self.active_space()
            .map_or(&[], |space| self.favorites_for(space))
    }

    pub fn favorite_index(&self, id: TabId) -> Option<usize> {
        let tab = self.visible_tabs().find(|tab| tab.id == id)?;
        self.active_favorites()
            .iter()
            .position(|saved| saved.root_url() == tab.root_url())
    }

    pub fn tabs(&self) -> impl Iterator<Item = &Tab> {
        self.favorites
            .values()
            .flatten()
            .chain(self.spaces.iter().flat_map(Space::tabs))
    }

    pub fn visible_tabs(&self) -> impl Iterator<Item = &Tab> {
        self.active_favorites()
            .iter()
            .chain(self.active_space().into_iter().flat_map(Space::tabs))
    }

    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs().find(|tab| tab.id == id)
    }

    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.favorites
            .values_mut()
            .flatten()
            .find(|tab| tab.id == id)
            .or_else(|| self.spaces.iter_mut().find_map(|space| space.tab_mut(id)))
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        let active = self.active_space()?.active?;
        self.visible_tabs().find(|tab| tab.id == active)
    }

    pub fn cycled(&self, direction: Direction) -> Option<TabId> {
        self.active_space()?.cycle(self.visible_tabs(), direction)
    }

    pub fn tab_at(&self, position: Position) -> Option<TabId> {
        Space::at(self.visible_tabs(), position)
    }

    pub fn space_of(&self, id: TabId) -> Option<SpaceId> {
        if self.is_favorite(id) {
            return self.active;
        }
        self.spaces
            .iter()
            .find(|space| {
                self.favorites_for(space).iter().any(|tab| tab.id == id) || space.tab(id).is_some()
            })
            .map(|space| space.id)
    }

    pub fn profile_of(&self, id: TabId) -> Option<&ProfileId> {
        self.favorites
            .iter()
            .find(|(_, tabs)| tabs.iter().any(|tab| tab.id == id))
            .map(|(profile, _)| profile)
            .or_else(|| {
                self.spaces
                    .iter()
                    .find(|space| space.tab(id).is_some())
                    .map(|space| &space.profile)
            })
    }

    pub fn activate(&mut self, id: TabId, now: Epoch) -> bool {
        let Some(space) = self.space_of(id) else {
            return false;
        };
        let Some(tab) = self.tab_mut(id) else {
            return false;
        };
        tab.last_active = now;
        self.active = Some(space);
        if let Some(space) = self.active_space_mut() {
            space.active = Some(id);
        }
        true
    }

    pub fn is_favorite(&self, id: TabId) -> bool {
        self.active_favorites().iter().any(|tab| tab.id == id)
    }

    pub fn close(&mut self, id: TabId) -> Option<Close> {
        if !self.is_favorite(id) {
            return self.active_space_mut()?.close(id);
        }
        if let Some(url) = self.tab_mut(id)?.reset_to_pin() {
            return Some(Close::Return(url));
        }
        for space in &mut self.spaces {
            space.leave(id);
        }
        Some(Close::Leave)
    }

    pub fn remove_pane(&mut self, index: usize, id: TabId, now: Epoch) -> Option<Tab> {
        let active = self.active_space()?.active?;
        let pane = self.tab_mut(active)?.detach(index)?;
        Some(self.detached_tab(id, pane, now))
    }

    pub fn detached_tab(&self, id: TabId, pane: Pane, now: Epoch) -> Tab {
        Tab::detached(self.active_tab(), id, pane, now)
    }

    pub fn edit_favorite(&mut self, space: SpaceId, url: &str, edited: Link) -> bool {
        let Some(profile) = self.space(space).map(|space| space.profile.clone()) else {
            return false;
        };
        let Some(tabs) = self.favorites.get_mut(&profile) else {
            return false;
        };
        if edited.url != url && tabs.iter().any(|tab| tab.root_url() == edited.url) {
            return false;
        }
        let Some(tab) = tabs.iter_mut().find(|tab| tab.root_url() == url) else {
            return false;
        };
        let renamed =
            trimmed(&edited.title).is_some_and(|title| title != tab.title() && tab.rename(title));
        if edited.url == url {
            return renamed;
        }
        tab.pinned_url = Some(edited.url);
        true
    }
}
