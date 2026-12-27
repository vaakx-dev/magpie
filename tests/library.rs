use magpie::{
    download::{Download, State},
    storage::{
        Store,
        arrange::{Item, Spot},
        clock::Epoch,
        library::{QueueEdit, Section, Target},
        session::{Close, Direction, Link, Pane, Section as Tabs, Space, SpaceId, Tab, TabId},
    },
};

fn link(name: &str) -> Link {
    Link {
        url: format!("https://media.example/{name}"),
        title: format!("Listen to {name}"),
    }
}

fn tab(id: u64, name: &str) -> Tab {
    let Link { url, title } = link(name);
    Tab::new(TabId(id), Pane { url, title }, Epoch(1))
}

#[test]
fn legacy_folder_pin_survives_navigation_and_close_returns_before_leaving() {
    let json = r#"{"id":1,"name":"Library","theme":"Work","favorites":[],"today":[],"active":3,"pinned":[{"kind":"folder","id":2,"name":"Music","collapsed":false,"items":[{"kind":"tab","id":3,"focused":0,"last_active":1,"panes":[{"url":"https://media.example/home","title":"Home"}]}]}]}"#;
    let id = TabId(3);
    let mut space: Space = serde_json::from_str(json).unwrap();
    let pin = space.tab_mut(id).unwrap();
    assert_eq!(pin.pinned_url(), Some("https://media.example/home"));
    *pin.pane_mut(0).unwrap() = tab(4, "episode").focused().clone();
    let mut restored: Space = serde_json::from_slice(&serde_json::to_vec(&space).unwrap()).unwrap();
    assert_eq!(
        restored.tab(id).unwrap().url(),
        "https://media.example/episode"
    );
    let Some(Close::Return(url)) = restored.close(id) else {
        panic!("expected navigation")
    };
    assert_eq!(url.as_str(), "https://media.example/home");
    assert_eq!(restored.active_tab().unwrap().url(), url.as_str());
    assert!(matches!(restored.close(id), Some(Close::Leave)));
    assert_eq!(restored.active, None);
    assert!(restored.tab(id).is_some());
}

#[test]
fn moving_a_pin_preserves_its_root_until_unpinned() {
    let mut space = Space::new(SpaceId(1), "Music", "Work");
    let id = TabId(1);
    space.open(tab(1, "home"));
    assert!(space.arrange(Item::Tab(id), Spot::Top(Tabs::Pinned)));
    space.tab_mut(id).unwrap().pane_mut(0).unwrap().url = link("next").url;
    assert!(space.arrange(Item::Tab(id), Spot::Top(Tabs::Pinned)));
    let pin = space.tab_mut(id).unwrap();
    assert_eq!(
        pin.reset_to_pin().unwrap().as_str(),
        "https://media.example/home"
    );
    assert!(pin.reset_to_pin().is_none());
    pin.pane_mut(0).unwrap().url = link("other").url;
    assert!(space.arrange(Item::Tab(id), Spot::Top(Tabs::Today)));
    assert_eq!(space.tab(id).unwrap().pinned_url(), None);
    assert!(matches!(space.close(id), Some(Close::Remove(_))));
}

#[test]
fn search_matches_terms_across_titles_and_urls_in_each_section() {
    let folder = tempfile::tempdir().unwrap();
    let mut store = Store::open(folder.path()).unwrap();
    let mut space = Space::new(SpaceId(1), "Music", "Work");
    let mut files = Vec::new();
    for (id, name) in [(1, "one"), (2, "two")] {
        let item = link(name);
        space.open(tab(id, name));
        store
            .session
            .favorites
            .entry(Default::default())
            .or_default()
            .push(Tab::favorite(TabId(id + 10), item.clone()));
        store.record_visit(&item.url, &item.title, Epoch(id));
        store.queue_edit(QueueEdit::Save(item.clone()));
        files.push(Download {
            url: item.url,
            path: item.title.into(),
            received_bytes: 0,
            total_bytes: None,
            state: State::Completed,
            pausable: false,
            speed: None,
            note: None,
        });
    }
    store.session.spaces.push(space);
    store.session.active = Some(SpaceId(1));
    store.archive_today(Epoch(3));
    for section in [
        Section::Archive,
        Section::Bookmarks,
        Section::PlayLater,
        Section::History,
        Section::Downloads,
    ] {
        let rows = store.library(section, "LiSTen example/TWO", files.iter());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].link, link("two"));
        assert!(store.library(section, "missing", files.iter()).is_empty());
    }
    store.session.spaces[0].open(tab(3, "three"));
    store.archive_today(Epoch(4));
    let rows = store.library(Section::Archive, "", files.iter());
    let Target::Restore(id, _) = rows[0].target else {
        panic!("not restorable")
    };
    assert_eq!(id, TabId(3));
    assert_eq!(
        store.archive.restore(id, &mut store.session, Epoch(5)),
        Some(SpaceId(1))
    );
    assert_eq!(
        store.session.spaces[0].active_tab().unwrap().url(),
        "https://media.example/three"
    );
    assert!(
        store
            .archive
            .restore(id, &mut store.session, Epoch(6))
            .is_none()
    );
}

#[test]
fn queue_order_and_removal_survive_restart_without_private_writes() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(folder.path()).unwrap();
    let other = store.new_window();
    let private = store.new_private_window();
    for name in ["one", "two", "three"] {
        assert!(store.queue_edit(QueueEdit::Save(link(name))));
    }
    assert!(!other.queue_edit(QueueEdit::Save(link("two"))));
    assert!(other.queue_edit(QueueEdit::Move(link("two").url, Direction::Backward)));
    assert!(!other.queue_edit(QueueEdit::Move(link("two").url, Direction::Backward)));
    assert!(store.queue_edit(QueueEdit::Remove(link("three").url)));
    assert!(
        private
            .library(Section::PlayLater, "", std::iter::empty())
            .is_empty()
    );
    assert!(private.queue_edit(QueueEdit::Save(link("private"))));
    store.flush().unwrap();
    let reopened = Store::open(folder.path()).unwrap();
    let items: Vec<_> = reopened
        .library(Section::PlayLater, "", std::iter::empty())
        .into_iter()
        .map(|entry| entry.link)
        .collect();
    assert_eq!(items, [link("two"), link("one")]);
}
