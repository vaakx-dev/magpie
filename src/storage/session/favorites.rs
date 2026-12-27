use super::{
    Close, Direction, Epoch, FavoriteEdit, Link, Pane, Position, ProfileId, Session, Space,
    SpaceId, Tab, TabId, trimmed,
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

    pub fn edit_favorite(
        &mut self,
        space: SpaceId,
        url: &str,
        edited: Link,
    ) -> Option<FavoriteEdit> {
        let profile = self.space(space)?.profile.clone();
        let tabs = self.favorites.get_mut(&profile)?;
        if edited.url != url && tabs.iter().any(|tab| tab.root_url() == edited.url) {
            return None;
        }
        let tab = tabs.iter_mut().find(|tab| tab.root_url() == url)?;
        let mut change = None;
        if edited.url != url {
            let target = url::Url::parse(&edited.url).ok()?;
            change = Some(FavoriteEdit::Updated);
            if tab.return_url().is_none() {
                tab.pane_mut(tab.focused_index())?
                    .url
                    .clone_from(&edited.url);
                change = Some(FavoriteEdit::Navigate(tab.id, target));
            }
            tab.pinned_url = Some(edited.url);
        }
        if let Some(title) = trimmed(&edited.title).filter(|title| *title != tab.title()) {
            tab.rename(title);
            change.get_or_insert(FavoriteEdit::Updated);
        }
        change
    }
}
