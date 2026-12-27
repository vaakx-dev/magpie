use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::clock::Epoch;
use super::query::Query;
use super::session::{Session, Space, SpaceId, Tab, TabId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub space: SpaceId,
    pub tabs: Vec<TabId>,
    pub active: Option<TabId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Archived {
    pub tab: Tab,
    pub space: SpaceId,
    pub archived: Epoch,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Archive {
    tabs: Vec<Archived>,
}

fn idle_tabs(space: &mut Space, now: Epoch, idle: Duration) -> Vec<Tab> {
    let active = space.active;
    let (stale, fresh) = space.today.drain(..).partition(|tab| {
        !tab.keep_loaded && Some(tab.id) != active && now.since(tab.last_active) >= idle
    });
    space.today = fresh;
    stale
}

impl Archive {
    pub fn sweep(&mut self, session: &mut Session, now: Epoch, idle: Duration) -> usize {
        let before = self.tabs.len();
        for space in &mut session.spaces {
            let space_id = space.id;
            let archived = idle_tabs(space, now, idle).into_iter().map(|tab| Archived {
                tab,
                space: space_id,
                archived: now,
            });
            self.tabs.extend(archived);
        }
        self.tabs.len() - before
    }

    pub fn list(&self) -> impl Iterator<Item = &Archived> {
        self.tabs.iter().rev()
    }

    pub fn search(&self, query: &str) -> Vec<&Archived> {
        let query = Query::new(query);
        self.list()
            .filter(|entry| query.matches(entry.tab.title(), entry.tab.url()))
            .collect()
    }

    pub fn archive_space_today(
        &mut self,
        session: &mut Session,
        space_id: SpaceId,
        now: Epoch,
    ) -> Option<Batch> {
        let space = session.space_mut(space_id)?;
        if space.today.is_empty() {
            return None;
        }
        let active = space
            .active
            .filter(|id| space.today.iter().any(|tab| tab.id == *id));
        if active.is_some() {
            space.active = None;
        }
        let mut tabs = Vec::with_capacity(space.today.len());
        for tab in space.today.drain(..) {
            tabs.push(tab.id);
            self.tabs.push(Archived {
                tab,
                space: space_id,
                archived: now,
            });
        }
        Some(Batch {
            space: space_id,
            tabs,
            active,
        })
    }

    pub fn restore_batch(
        &mut self,
        batch: &Batch,
        session: &mut Session,
        now: Epoch,
    ) -> Option<SpaceId> {
        let space = session.home(batch.space)?;
        let mut restored = Vec::with_capacity(batch.tabs.len());
        for id in &batch.tabs {
            let Some(index) = self.tabs.iter().position(|entry| entry.tab.id == *id) else {
                continue;
            };
            let mut entry = self.tabs.remove(index);
            entry.tab.last_active = now;
            restored.push(entry.tab);
        }
        if restored.is_empty() {
            return None;
        }
        let target = space.id;
        space.today.extend(restored);
        if let Some(active) = batch.active
            && space.tab(active).is_some()
        {
            space.active = Some(active);
        }
        Some(target)
    }

    pub fn restore(&mut self, id: TabId, session: &mut Session, now: Epoch) -> Option<SpaceId> {
        let index = self.tabs.iter().position(|entry| entry.tab.id == id)?;
        let space = session.home(self.tabs[index].space)?;
        let entry = self.tabs.remove(index);
        Some(space.reopen(entry.tab, now))
    }
}
