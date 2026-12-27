use std::{cmp::Reverse, path::PathBuf};

use super::{
    Store,
    clock::Epoch,
    query::Query,
    session::{Direction, Link, TabId},
};
use crate::download::{Download, State};

pub(super) const QUEUE_FILE: &str = "play-later.json";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Archive,
    Downloads,
    Bookmarks,
    History,
    PlayLater,
}

#[derive(Clone)]
pub enum Target {
    Restore(TabId, Epoch),
    File(PathBuf),
    Downloads,
    Page,
    Play,
}

#[derive(Clone)]
pub struct Entry {
    pub link: Link,
    pub target: Target,
}

pub enum QueueEdit {
    Save(Link),
    Move(String, Direction),
    Remove(String),
}

fn can_save(queue: &[Link], url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "https" | "http"))
        && !queue.iter().any(|item| item.url == url)
}

fn apply(queue: &mut Vec<Link>, edit: QueueEdit) -> Option<()> {
    match edit {
        QueueEdit::Save(link) => {
            if !can_save(queue, &link.url) {
                return None;
            }
            queue.push(link);
        }
        QueueEdit::Move(url, direction) => {
            let from = queue.iter().position(|item| item.url == url)?;
            let to = match direction {
                Direction::Backward => from.checked_sub(1)?,
                Direction::Forward => (from + 1 < queue.len()).then_some(from + 1)?,
            };
            queue.swap(from, to);
        }
        QueueEdit::Remove(url) => {
            let index = queue.iter().position(|item| item.url == url)?;
            queue.remove(index);
        }
    }
    Some(())
}

impl Store {
    pub fn queue_edit(&self, edit: QueueEdit) -> bool {
        let mut queue = self.queue.borrow_mut();
        if apply(&mut queue, edit).is_none() {
            return false;
        }
        if !self.role.private() {
            self.save_json(QUEUE_FILE, queue.clone());
        }
        true
    }

    pub fn play_later_link(&self, url: &str, title: &str) -> Option<Link> {
        can_save(&self.queue.borrow(), url).then(|| Link {
            url: url.into(),
            title: title.into(),
        })
    }

    pub fn library<'a>(
        &self,
        section: Section,
        text: &str,
        downloads: impl Iterator<Item = &'a Download>,
    ) -> Vec<Entry> {
        let query = Query::new(text);
        let mut entries = Vec::new();
        let mut add = |title: &str, url: &str, target| {
            if text.is_empty() || query.matches(title, url) {
                entries.push(Entry {
                    link: Link {
                        title: title.into(),
                        url: url.into(),
                    },
                    target,
                });
            }
        };
        match section {
            Section::Archive => {
                for entry in self.archive.list() {
                    add(
                        entry.tab.title(),
                        entry.tab.url(),
                        Target::Restore(entry.tab.id, entry.archived),
                    );
                }
            }
            Section::Bookmarks => {
                for tab in self.session.active_favorites() {
                    add(tab.title(), tab.root_url(), Target::Page);
                }
                for space in &self.session.spaces {
                    for tab in space.pinned_tabs() {
                        add(
                            tab.title(),
                            tab.pinned_url().unwrap_or(tab.url()),
                            Target::Page,
                        );
                    }
                }
            }
            Section::History => {
                let history = self.history();
                let mut visits: Vec<_> = history
                    .visits()
                    .filter(|visit| text.is_empty() || query.matches(&visit.title, &visit.url))
                    .collect();
                visits.sort_by_key(|visit| Reverse(visit.last_visit));
                entries.extend(visits.into_iter().map(|visit| Entry {
                    link: Link {
                        title: visit.title.clone(),
                        url: visit.url.clone(),
                    },
                    target: Target::Page,
                }));
            }
            Section::PlayLater => {
                for link in self.queue.borrow().iter() {
                    add(&link.title, &link.url, Target::Play);
                }
            }
            Section::Downloads => {
                for file in downloads {
                    let target = match file.state {
                        State::Completed => Target::File(file.path.clone()),
                        _ => Target::Downloads,
                    };
                    add(&file.name(), &file.url, target);
                }
            }
        }
        entries
    }
}
