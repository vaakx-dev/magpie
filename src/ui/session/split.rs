use super::*;

impl Browser {
    fn default_partner(&self) -> Option<TabId> {
        let active = self.current().active?;
        self.current()
            .today
            .iter()
            .find(|tab| tab.id != active && !tab.keep_loaded && tab.panes().len() == 1)
            .map(|tab| tab.id)
    }

    pub(in crate::ui) fn split(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.current().active.is_none() || self.split_active() {
            return;
        }
        match self.default_partner() {
            Some(id) => self.split_with(Partner::Tab(id), cx),
            None => {
                self.split_with(Partner::Page(session::Pane::default()), cx);
                self.show_palette(Mode::Everything(Target::Current), String::new(), window, cx);
            }
        }
    }

    fn take_partner(
        &mut self,
        partner: Partner,
        volume: u8,
        cx: &mut Context<Self>,
    ) -> Option<(session::Pane, Pane)> {
        let (stored, live) = match partner {
            Partner::Tab(id) => {
                let tab = self.current_mut().remove(id)?;
                (
                    tab.focused().clone(),
                    self.live.remove(&id).and_then(|mut panes| panes.pop()),
                )
            }
            Partner::Preview => {
                let (stored, live) = self.take_preview(cx)?;
                (stored, Some(live))
            }
            Partner::Page(stored) => (stored, None),
        };
        let pane = match live {
            Some(pane) => {
                pane.view.update(cx, |view, cx| {
                    view.wake(cx);
                    view.set_volume(volume, cx);
                });
                pane
            }
            None => self.pane(
                &stored,
                &self.current().profile,
                crate::webview::Volume::new(volume),
                cx,
            ),
        };
        Some((stored, pane))
    }

    pub(in crate::ui) fn partner(&self, id: TabId) -> Option<Partner> {
        let space = self.current();
        let tab = space.tab(id)?;
        let movable =
            !tab.keep_loaded && space.section(id) == Some(Section::Today) && tab.panes().len() == 1;
        Some(match movable {
            true => Partner::Tab(id),
            false => Partner::Page(tab.focused().clone()),
        })
    }

    pub(in crate::ui) fn split_with(&mut self, partner: Partner, cx: &mut Context<Self>) {
        self.place_partner(partner, PaneSide::Right, cx);
    }

    pub(in crate::ui) fn place_partner(
        &mut self,
        partner: Partner,
        side: PaneSide,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.store.session.active_tab() else {
            return;
        };
        let (active, volume) = (tab.id, tab.volume());
        if matches!(partner, Partner::Tab(id) if id == active) {
            return;
        }
        self.wake(active, cx);
        let Some((stored, live)) = self.take_partner(partner, volume, cx) else {
            return;
        };
        let displaced = self
            .store
            .session
            .tab_mut(active)
            .and_then(|tab| tab.place_pane(side, stored));
        let Some(panes) = self.live.get_mut(&active) else {
            return;
        };
        let index = side.index();
        if let Some(stored) = displaced {
            let old = std::mem::replace(&mut panes[index], live);
            let tab =
                self.store
                    .session
                    .detached_tab(self.store.next_tab_id(), stored, Epoch::now());
            self.live.insert(tab.id, vec![old]);
            self.current_mut().open(tab);
        } else {
            panes.insert(index, live);
        }
        self.bookmarks_changed(cx);
        cx.notify();
    }

    pub(in crate::ui) fn open_in_split(&mut self, url: &Url, cx: &mut Context<Self>) {
        let page = session::Pane {
            url: url.to_string(),
            title: String::new(),
        };
        self.preview = None;
        self.split_with(Partner::Page(page), cx);
    }

    pub(in crate::ui) fn unsplit(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.store.session.active_tab().and_then(Tab::split_focus) {
            self.detach_pane(index, cx);
        }
    }

    fn remove_pane(&mut self, index: usize) -> Option<(Tab, Pane)> {
        let active = self.current().active?;
        self.live.get(&active)?.get(index)?;
        let id = self.store.next_tab_id();
        let tab = self.store.session.remove_pane(index, id, Epoch::now())?;
        let live = self.live.get_mut(&active)?.remove(index);
        self.split_divider.ratio = 0.5;
        Some((tab, live))
    }

    pub(in crate::ui) fn detach_pane(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((tab, pane)) = self.remove_pane(index) else {
            return;
        };
        self.live.insert(tab.id, vec![pane]);
        self.current_mut().open(tab);
        self.bookmarks_changed(cx);
        cx.notify();
    }

    pub(in crate::ui) fn close_pane(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some((tab, _)) = self.remove_pane(index) else {
            return;
        };
        self.closed.push(Closed {
            tab,
            space: self.current().id,
        });
        self.bookmarks_changed(cx);
        cx.notify();
    }

    pub(in crate::ui) fn swap_panes(&mut self, cx: &mut Context<Self>) {
        let Some(active) = self.current().active else {
            return;
        };
        if !self
            .store
            .session
            .tab_mut(active)
            .is_some_and(Tab::swap_panes)
        {
            return;
        }
        if let Some(panes) = self.live.get_mut(&active)
            && panes.len() == 2
        {
            panes.swap(0, 1);
        }
        self.bookmarks_changed(cx);
        cx.notify();
    }

    pub(in crate::ui) fn focus_next_pane(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.store.session.active_tab() else {
            return;
        };
        let count = tab.panes().len();
        if count < 2 {
            return;
        }
        let next = (tab.focused_index() + 1) % count;
        self.focus_pane(next, cx);
    }

    pub(in crate::ui) fn focus_pane(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(active) = self.current().active else {
            return;
        };
        if self
            .store
            .session
            .tab_mut(active)
            .is_some_and(|tab| tab.focus(index))
        {
            self.save_session();
        }
        cx.notify();
    }
}
