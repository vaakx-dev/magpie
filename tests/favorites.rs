use magpie::storage::{
    Store,
    clock::Epoch,
    profile::Profiles,
    session::{Pane, Session, Space, SpaceId, Tab, TabId},
};
use serde_json::json;

#[test]
fn legacy_favorites_merge_in_space_order_and_keep_live_state_per_profile() {
    let mail = "https://mail.example/";
    let docs = "https://docs.example/";
    let news = "https://news.example/";
    let mail_link = json!({"title":"Inbox", "url":mail});
    let live = json!({"id":40,"panes":[{"title":"Thread", "url":"https://mail.example/thread"}], "focused":0,"last_active":91,"keep_loaded":true,"volume":45,"pinned_url":mail});
    let legacy = json!({"active":2,"spaces":[
        {"id":1,"name":"One","theme":"Work","favorites":[mail_link,{"title":"Docs","url":docs}],"pinned":[],"today":[]},
        {"id":2,"name":"Two","theme":"Studio","favorites":[{"title":"News","url":news},mail_link],"favorite_tabs":{(mail):live},"pinned":[],"today":[],"active":40},
        {"id":3,"name":"Three","theme":"Lab","profile":"other","favorites":[mail_link],"pinned":[],"today":[]}
    ]});
    let mut session: Session = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(session, serde_json::from_value::<Session>(legacy).unwrap());
    let roots: Vec<_> = session
        .active_favorites()
        .iter()
        .map(Tab::root_url)
        .collect();
    assert_eq!(roots, [mail, docs, news]);
    assert_eq!(serde_json::to_value(session.active_tab()).unwrap(), live);
    assert_eq!(session.tabs().count(), 4);
    session.active = Some(SpaceId(1));
    assert!(session.activate(TabId(40), Epoch(100)));
    assert_eq!(session.active, Some(SpaceId(1)));
    assert_eq!(
        session.active_tab().unwrap().url(),
        "https://mail.example/thread"
    );
    session.active = Some(SpaceId(3));
    assert_eq!(session.active_favorites().len(), 1);
    assert_ne!(session.active_favorites()[0].id, TabId(40));
    assert_eq!(session.active_favorites()[0].title(), "Inbox");
    let other = session.active_space().unwrap().profile.clone();
    session.active = Some(SpaceId(1));
    assert!(session.assign_profile(SpaceId(1), &other));
    assert!(session.active_tab().is_none());
    assert_eq!(session.active_favorites().len(), 1);
    session.active = Some(SpaceId(2));
    assert_eq!(session.active_tab().unwrap().id, TabId(40));
    assert_eq!(
        session,
        serde_json::from_str::<Session>(&serde_json::to_string(&session).unwrap()).unwrap()
    );
}

#[test]
fn duplicate_live_roots_keep_the_second_page_pinned_in_its_original_space() {
    let root = "https://site.example/";
    let spaces = [1,2].map(|id| json!({"id":id,"name":"Work","theme":"Work","active":id,"pinned":[],"today":[],"favorites":[{"url":root,"title":"Root"}],"favorite_tabs":{(root):{"id":id,"focused":0,"last_active":99,"panes":[{"title":"Page","url":format!("{root}{id}")}]}}}));
    let session: Session = serde_json::from_value(json!({"active":2,"spaces":spaces})).unwrap();
    assert_eq!(session.active_favorites().len(), 1);
    assert_eq!(
        session.active_favorites()[0].url(),
        "https://site.example/1"
    );
    assert_eq!(
        session.active_tab().unwrap().url(),
        "https://site.example/2"
    );
    assert_eq!(session.spaces[1].pinned_tabs()[0].pinned_url(), Some(root));
}

#[test]
fn migrated_links_do_not_reuse_archived_ids_when_a_tab_is_restored() {
    let folder = tempfile::tempdir().unwrap();
    let legacy = json!({"active":1,"spaces":[{"id":1,"name":"Work","theme":"Work","today":[],"pinned":[],"favorites":[{"title":"Mail","url":"https://mail.example/"}]}]});
    let archive = json!({"tabs":[{"space":1,"archived":2,"tab":{"id":1,"focused":0,"last_active":1,"panes":[{"title":"Other","url":"https://other.example/"}]}}]});
    std::fs::write(folder.path().join("archive.json"), archive.to_string()).unwrap();
    std::fs::write(folder.path().join("session.json"), legacy.to_string()).unwrap();
    let mut store = Store::open(folder.path()).unwrap();
    let favorite = store.session.active_favorites()[0].id;
    assert_ne!(favorite, TabId(1));
    store
        .archive
        .restore(TabId(1), &mut store.session, Epoch(5))
        .unwrap();
    assert_eq!(
        store.session.active_tab().unwrap().url(),
        "https://other.example/"
    );
    assert!(store.session.activate(favorite, Epoch(6)));
    assert_eq!(
        store.session.active_tab().unwrap().url(),
        "https://mail.example/"
    );
}

#[test]
fn deleted_profile_conflicts_stay_out_of_unrelated_spaces() {
    let mut profiles = Profiles::default();
    let other = profiles.create("Other").unwrap();
    let deleted = profiles.create("Old").unwrap();
    let mut session = Session::default();
    let mut space = Space::new(SpaceId(1), "Other", "Work");
    space.profile = other;
    session.spaces.push(space);
    session.active = Some(SpaceId(1));
    let root = "https://mail.example/";
    let favorite = |id| {
        Tab::favorite(
            TabId(id),
            magpie::storage::session::Link {
                url: root.into(),
                title: "Inbox".into(),
            },
        )
    };
    session
        .favorites
        .insert(Default::default(), vec![favorite(1)]);
    let mut live = favorite(2);
    live.pane_mut(0).unwrap().url = "https://mail.example/thread".into();
    session
        .favorites
        .insert(deleted.clone(), vec![live.clone()]);
    assert!(profiles.delete(&deleted));
    assert!(session.keep_profiles(&profiles));
    assert!(session.visible_tabs().next().is_none());
    let recovered = session
        .spaces
        .iter()
        .find(|space| space.profile.built_in())
        .unwrap();
    assert_eq!(session.favorites_for(recovered), &[favorite(1)]);
    assert_eq!(recovered.pinned_tabs(), vec![&live]);
    assert!(!session.keep_profiles(&profiles));
}

fn save_favorite(store: &mut Store, url: &str) {
    let mut space = Space::new(SpaceId(1), "Work", "Work");
    space.open(Tab::new(
        TabId(1),
        Pane {
            url: url.into(),
            title: "Page".into(),
        },
        Epoch(1),
    ));
    store.session.spaces.push(space);
    store.session.active = Some(SpaceId(1));
    assert!(store.session.active_favorites().is_empty());
    assert!(store.session.favorite_tab(TabId(1), 0));
    store.save().unwrap();
}

#[test]
fn private_favorites_are_isolated_per_window_and_never_persisted() {
    let folder = tempfile::tempdir().unwrap();
    let mut normal = Store::open(folder.path()).unwrap();
    save_favorite(&mut normal, "https://normal.example/");
    let mut private = normal.new_private_window();
    save_favorite(&mut private, "https://private.example/");
    private.replace_session(normal.session.clone());
    assert_eq!(
        private.session.active_favorites()[0].url(),
        "https://private.example/"
    );
    assert!(normal.new_private_window().session.favorites.is_empty());
    assert_eq!(
        normal.session.active_favorites()[0].url(),
        "https://normal.example/"
    );
    assert_eq!(Store::open(folder.path()).unwrap().session, normal.session);
}
