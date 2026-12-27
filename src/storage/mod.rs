pub mod archive;
pub mod arrange;
pub mod clock;
pub mod closed;
pub mod downloads;
pub mod favicon;
pub mod history;
pub mod library;
pub mod permissions;
pub mod profile;
pub mod query;
pub mod recovery;
pub mod search;
pub mod session;
pub mod thumbnail;
pub mod writer;
pub mod zapper;

use magpie_engine::blocker::{Protection, Shield};
use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::Duration;

use crate::role::Role;
use archive::Archive;
use clock::Epoch;
use history::History;
use magpie_engine::file;
use profile::Profiles;
use search::{OpenTab, SearchResult, Sources};
use serde::Serialize;
use session::{Session, TabId};
use writer::Writer;

const SHIELD_FILE: &str = "shield-origins.json";
const APP_FOLDER: &str = "Magpie";
const SESSION_FILE: &str = "session.json";
const SESSION_BACKUP_FILE: &str = "session.backup.json";
const HISTORY_FILE: &str = "history.json";
const DOWNLOADS_FILE: &str = "downloads.json";
const ARCHIVE_FILE: &str = "archive.json";
const PROFILES_FILE: &str = "profiles.json";
const PAUSED_SITES_FILE: &str = "paused-sites.json";
const FAVICON_FOLDER: &str = "favicons";
const THUMBNAIL_FOLDER: &str = "thumbs";

pub struct Store {
    folder: PathBuf,
    role: Role,
    pub session: Session,
    history: Arc<RwLock<History>>,
    writer: Writer,
    profiles: Rc<RefCell<Profiles>>,
    zapper: Rc<RefCell<zapper::Rules>>,
    pub archive: Archive,
    queue: Rc<RefCell<Vec<session::Link>>>,
}

fn remove_folder(folder: &Path) -> io::Result<()> {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

pub fn default_folder() -> io::Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is not set"))?;
    Ok(PathBuf::from(local).join(APP_FOLDER))
}

impl Store {
    pub fn open(folder: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(folder)?;
        let profiles: Profiles = file::load(&folder.join(PROFILES_FILE))?;
        let mut session: Session = recovery::load(
            &folder.join(SESSION_FILE),
            &folder.join(SESSION_BACKUP_FILE),
        )?;
        let archive: Archive = file::load(&folder.join(ARCHIVE_FILE))?;
        session.reserve_archived_ids(archive.list().map(|entry| entry.tab.id));
        session.keep_profiles(&profiles);
        let mut zapper: zapper::Rules = file::load(&folder.join(zapper::FILE))?;
        zapper.sanitize();
        let history = file::load(&folder.join(HISTORY_FILE))?;
        Ok(Self {
            folder: folder.to_owned(),
            role: Role::Primary,
            session,
            writer: Writer::spawn()?,
            history: Arc::new(RwLock::new(history)),
            profiles: Rc::new(RefCell::new(profiles)),
            zapper: Rc::new(RefCell::new(zapper)),
            archive,
            queue: Rc::new(RefCell::new(file::load(&folder.join(library::QUEUE_FILE))?)),
        })
    }

    fn sibling(&self, role: Role) -> Self {
        Self {
            folder: self.folder.clone(),
            role,
            session: Session::default(),
            history: Arc::clone(&self.history),
            writer: self.writer.clone(),
            profiles: Rc::clone(&self.profiles),
            zapper: if role.private() {
                Rc::default()
            } else {
                Rc::clone(&self.zapper)
            },
            archive: Archive::default(),
            queue: if role.private() {
                Rc::default()
            } else {
                Rc::clone(&self.queue)
            },
        }
    }

    pub fn new_window(&self) -> Self {
        self.sibling(Role::Secondary)
    }

    pub fn new_private_window(&self) -> Self {
        self.sibling(Role::Private)
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn downloads_file(&self) -> Option<PathBuf> {
        (!self.role.private()).then(|| self.folder.join(DOWNLOADS_FILE))
    }

    pub fn open_default() -> io::Result<Self> {
        Self::open(&default_folder()?)
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    pub fn history(&self) -> RwLockReadGuard<'_, History> {
        self.history.read().expect("history lock poisoned")
    }

    pub fn shared_history(&self) -> Arc<RwLock<History>> {
        Arc::clone(&self.history)
    }

    pub fn history_mut(&self) -> RwLockWriteGuard<'_, History> {
        self.history.write().expect("history lock poisoned")
    }

    pub fn favicons(&self) -> favicon::Cache {
        favicon::Cache::new(self.folder.join(FAVICON_FOLDER), self.role)
    }

    pub fn thumbnails(&self) -> thumbnail::Cache {
        thumbnail::Cache::new(self.folder.join(THUMBNAIL_FOLDER), self.role)
    }

    pub fn profiles(&self) -> Ref<'_, Profiles> {
        self.profiles.borrow()
    }

    pub fn profiles_mut(&self) -> RefMut<'_, Profiles> {
        self.profiles.borrow_mut()
    }

    pub fn save_profiles(&self) -> io::Result<()> {
        file::save(&self.folder.join(PROFILES_FILE), &*self.profiles())
    }

    pub fn record_visit(&self, url: &str, title: &str, now: Epoch) {
        if self.role.private() {
            return;
        }
        self.history_mut().record(url, title, now);
        self.save_history();
    }

    pub fn forget_visit(&self, url: &str) {
        if self.role.private() {
            return;
        }
        self.history_mut().forget(url);
        self.save_history();
    }

    pub fn clear_history(&self) {
        if self.role.private() {
            return;
        }
        self.history_mut().clear();
        self.save_history();
    }

    pub fn clear_browsing_data(&self) -> io::Result<()> {
        if self.role.private() {
            return Ok(());
        }
        self.clear_history();
        remove_folder(&self.folder.join(THUMBNAIL_FOLDER))?;
        remove_folder(&self.folder.join(FAVICON_FOLDER))
    }

    fn save_json<T: Serialize + Send + 'static>(&self, name: &str, value: T) {
        self.writer
            .save(self.folder.join(name), move |path| file::save(path, &value));
    }

    pub fn save_session(&self) {
        if self.role.keeps_session() {
            self.save_json(SESSION_FILE, self.session.clone());
        }
    }

    fn save_history(&self) {
        let history = Arc::clone(&self.history);
        self.writer
            .save(self.folder.join(HISTORY_FILE), move |path| {
                let snapshot = history.read().expect("history lock poisoned").clone();
                file::save(path, &snapshot)
            });
    }

    pub fn save_archive(&self) {
        if self.role.keeps_session() {
            self.save_json(ARCHIVE_FILE, self.archive.clone());
        }
    }

    pub fn flush(&self) -> io::Result<()> {
        self.writer.flush()
    }

    pub fn save(&self) -> io::Result<()> {
        self.save_session();
        self.save_history();
        self.save_archive();
        self.flush()
    }

    pub fn load_shield_overrides(&self, shield: &Shield) -> io::Result<()> {
        let sites: BTreeMap<String, Protection> = file::load(&self.folder.join(SHIELD_FILE))?;
        for (site, protection) in sites {
            if let Ok(url) = url::Url::parse(&site) {
                shield.set_override(&url, Some(protection));
            }
        }
        Ok(())
    }

    pub fn save_shield_overrides(&self, shield: &Shield) {
        if !self.role.private() {
            self.save_json(SHIELD_FILE, shield.overrides());
        }
    }

    pub fn paused_sites(&self) -> io::Result<BTreeSet<String>> {
        file::load(&self.folder.join(PAUSED_SITES_FILE))
    }

    pub fn save_paused_sites(&self, sites: &BTreeSet<String>) -> io::Result<()> {
        if self.role.private() {
            return Ok(());
        }
        file::save(&self.folder.join(PAUSED_SITES_FILE), sites)
    }

    pub fn replace_session(&mut self, mut session: Session) {
        if self.role.private() {
            return;
        }
        session.shift_tab_ids(self.next_tab_id().0);
        session.keep_profiles(&self.profiles());
        self.session = session;
    }

    pub fn next_tab_id(&self) -> TabId {
        let open = self.session.tabs();
        let archived = self.archive.list().map(|entry| &entry.tab);
        let largest = open.chain(archived).map(|tab| tab.id.0).max();
        TabId(largest.map_or(1, |id| id + 1))
    }

    pub fn sweep(&mut self, now: Epoch, idle: Duration) -> usize {
        self.archive.sweep(&mut self.session, now, idle)
    }

    pub fn archive_today(&mut self, now: Epoch) -> usize {
        for space in &mut self.session.spaces {
            space.active = None;
        }
        self.sweep(now, Duration::ZERO)
    }

    pub fn archive_space_today(
        &mut self,
        space: session::SpaceId,
        now: Epoch,
    ) -> Option<archive::Batch> {
        self.archive
            .archive_space_today(&mut self.session, space, now)
    }

    pub fn restore_batch(
        &mut self,
        batch: &archive::Batch,
        now: Epoch,
    ) -> Option<session::SpaceId> {
        self.archive.restore_batch(batch, &mut self.session, now)
    }

    pub fn search(&self, query: &str, open_tabs: &[OpenTab], now: Epoch) -> Vec<SearchResult> {
        let history = self.history();
        let sources = Sources {
            open_tabs,
            session: &self.session,
            history: &history,
            archive: &self.archive,
            now,
        };
        search::search(query, &sources)
    }
}
