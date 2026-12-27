use std::collections::{BTreeMap, HashSet};

use serde::Deserialize;

use super::{Link, Pinned, ProfileId, Session, Space, SpaceId, Tab, TabId};

#[derive(Deserialize)]
struct StoredSpace {
    #[serde(flatten)]
    space: Space,
    #[serde(default)]
    favorites: Vec<Link>,
    #[serde(default)]
    favorite_tabs: BTreeMap<String, Tab>,
}

#[derive(Deserialize)]
pub(super) struct StoredSession {
    spaces: Vec<StoredSpace>,
    active: Option<SpaceId>,
    #[serde(default)]
    favorites: BTreeMap<ProfileId, Vec<Tab>>,
}

impl Session {
    pub(in crate::storage) fn reserve_archived_ids(&mut self, ids: impl Iterator<Item = TabId>) {
        if self.favorites.is_empty() {
            return;
        }
        let reserved: HashSet<_> = ids.collect();
        if reserved.is_empty() {
            return;
        }
        let mut next = self
            .tabs()
            .map(|tab| tab.id.0)
            .chain(reserved.iter().map(|id| id.0))
            .max()
            .unwrap_or_default();
        for tab in self
            .favorites
            .values_mut()
            .flatten()
            .filter(|tab| reserved.contains(&tab.id))
        {
            next += 1;
            for space in &mut self.spaces {
                if space.active == Some(tab.id) {
                    space.active = Some(TabId(next));
                }
            }
            tab.id = TabId(next);
        }
    }
}

impl StoredSpace {
    fn migrate(
        mut self,
        tabs: &mut Vec<Tab>,
        next: &mut u64,
        generated: &mut HashSet<TabId>,
    ) -> Space {
        let mut entries = Vec::new();
        for link in self.favorites {
            let live = self.favorite_tabs.remove(&link.url);
            entries.push((link, live));
        }
        entries.extend(self.favorite_tabs.into_iter().map(|(url, tab)| {
            (
                Link {
                    url,
                    title: String::new(),
                },
                Some(tab),
            )
        }));
        for (link, live) in entries {
            let root = live.as_ref().and_then(Tab::pinned_url).unwrap_or(&link.url);
            let existing = tabs.iter_mut().find(|tab| tab.root_url() == root);
            let Some(mut tab) = live else {
                if existing.is_none() {
                    *next += 1;
                    generated.insert(TabId(*next));
                    tabs.push(Tab::favorite(TabId(*next), link));
                }
                continue;
            };
            tab.pinned_url.get_or_insert(link.url);
            if tab.title().is_empty()
                && let Some(pane) = tab.pane_mut(tab.focused_index())
            {
                pane.title = link.title;
            }
            match existing {
                None => tabs.push(tab),
                Some(saved) if generated.remove(&saved.id) => *saved = tab,
                Some(_) => self.space.pinned.push(Pinned::tab(tab)),
            }
        }
        self.space
    }
}

impl From<StoredSession> for Session {
    fn from(stored: StoredSession) -> Self {
        let mut favorites = stored.favorites;
        for tab in favorites.values_mut().flatten() {
            tab.set_pinned(true);
        }
        let mut next = stored
            .spaces
            .iter()
            .flat_map(|space| space.space.tabs().chain(space.favorite_tabs.values()))
            .chain(favorites.values().flatten())
            .map(|tab| tab.id.0)
            .max()
            .unwrap_or_default();
        let mut generated = HashSet::new();
        let spaces = stored
            .spaces
            .into_iter()
            .map(|stored| {
                if stored.favorites.is_empty() && stored.favorite_tabs.is_empty() {
                    return stored.space;
                }
                let tabs = favorites.entry(stored.space.profile.clone()).or_default();
                stored.migrate(tabs, &mut next, &mut generated)
            })
            .collect();
        Self {
            spaces,
            active: stored.active,
            favorites,
        }
    }
}
