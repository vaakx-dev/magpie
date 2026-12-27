use std::time::Duration;

use magpie::storage::arrange::{Item, Spot};
use magpie::storage::clock::Epoch;
use magpie::storage::closed::{CAPACITY, Closed, Stack};
use magpie::storage::session::{
    Close, Direction, Folder, FolderId, Link, Pane, PaneSide, Pinned, Position, Section, Session,
    Space, SpaceId, Tab, TabId,
};
use magpie::webview::sleep::{Activity, IDLE_BEFORE_SLEEP};
use magpie::webview::{Audio, Visibility};

const START: Epoch = Epoch(1_800_000_000);
const MINUTE: Duration = Duration::from_secs(60);

fn tab(id: u64) -> Tab {
    let pane = Pane {
        url: format!("https://site{id}.example.com/"),
        title: format!("Site {id}"),
    };
    Tab::new(TabId(id), pane, START)
}

fn today(space: &Space) -> Vec<u64> {
    space.today.iter().map(|tab| tab.id.0).collect()
}

fn outline(items: &[Pinned]) -> String {
    let names: Vec<String> = items
        .iter()
        .map(|item| match item {
            Pinned::Tab(tab) => tab.id.0.to_string(),
            Pinned::Folder(folder) => format!("[{}]", outline(&folder.items)),
        })
        .collect();
    names.join(" ")
}

fn space() -> Space {
    let mut space = Space::new(SpaceId(1), "Work", "Work");
    let mut docs = Folder::new(FolderId(10), "Docs");
    let mut specs = Folder::new(FolderId(11), "Specs");
    specs.items.push(Pinned::tab(tab(3)));
    docs.items.push(Pinned::tab(tab(2)));
    docs.items.push(Pinned::Folder(specs));
    space.pinned.push(Pinned::tab(tab(1)));
    space.pinned.push(Pinned::Folder(docs));
    space.today.extend([tab(4), tab(5), tab(6)]);
    space.active = Some(TabId(4));
    space
}

fn closed(id: u64) -> Closed {
    Closed {
        tab: tab(id),
        space: SpaceId(1),
    }
}

#[test]
fn closed_tabs_reopen_newest_first_and_only_the_most_recent_are_kept() {
    let mut stack = Stack::default();
    let pushed = CAPACITY as u64 + 2;
    (1..=pushed).for_each(|id| stack.push(closed(id)));

    let reopened: Vec<u64> = std::iter::from_fn(|| stack.take(0))
        .map(|entry| entry.tab.id.0)
        .collect();

    let expected: Vec<u64> = (3..=pushed).rev().collect();
    assert_eq!(reopened, expected);
    assert_eq!(stack.take(0), None);
}

#[test]
fn a_closed_tab_reopens_from_anywhere_in_the_stack() {
    let mut stack = Stack::default();
    (1..=4).for_each(|id| stack.push(closed(id)));

    let picked = stack.take(1).map(|entry| entry.tab.id.0);
    let left: Vec<u64> = stack.newest_first().map(|entry| entry.tab.id.0).collect();

    assert_eq!(picked, Some(3));
    assert_eq!(left, [4, 2, 1]);
    assert_eq!(stack.take(3), None);
}

#[test]
fn today_tabs_reorder_before_and_after_other_tabs() {
    let mut space = space();

    assert!(space.arrange(Item::Tab(TabId(6)), Spot::Before(Item::Tab(TabId(4)))));
    assert_eq!(today(&space), [6, 4, 5]);
    assert!(space.arrange(Item::Tab(TabId(6)), Spot::After(Item::Tab(TabId(5)))));
    assert_eq!(today(&space), [4, 5, 6]);
    assert!(space.arrange(Item::Tab(TabId(5)), Spot::Top(Section::Today)));
    assert_eq!(today(&space), [5, 4, 6]);
    assert_eq!(space.active, Some(TabId(4)));
}

fn opened_beside(active: Option<u64>) -> Vec<u64> {
    let mut space = space();
    space.active = active.map(TabId);
    space.open(tab(7));
    assert_eq!(outline(&space.pinned), "1 [2 [3]]");
    today(&space)
}

#[test]
fn new_tabs_open_right_after_the_active_tab_and_below_pinned_tabs() {
    assert_eq!(opened_beside(Some(4)), [4, 7, 5, 6]);
    assert_eq!(opened_beside(Some(5)), [4, 5, 7, 6]);
    assert_eq!(opened_beside(Some(6)), [4, 5, 6, 7]);
    assert_eq!(opened_beside(Some(1)), [7, 4, 5, 6]);
    assert_eq!(opened_beside(Some(3)), [7, 4, 5, 6]);
    assert_eq!(opened_beside(None), [7, 4, 5, 6]);

    let mut empty = Space::new(SpaceId(1), "Work", "Work");
    empty.open(tab(7));
    assert_eq!(today(&empty), [7]);
}

#[test]
fn a_reopened_tab_lands_after_the_active_tab_and_becomes_active() {
    let mut space = space();
    space.active = Some(TabId(5));

    space.reopen(tab(7), START);
    space.reopen(tab(8), START);

    assert_eq!(today(&space), [4, 5, 7, 8, 6]);
    assert_eq!(space.active, Some(TabId(8)));
}

#[test]
fn tabs_move_between_today_pinned_and_folders() {
    let mut space = space();

    assert!(space.arrange(Item::Tab(TabId(5)), Spot::Into(FolderId(11))));
    assert!(space.arrange(Item::Tab(TabId(1)), Spot::After(Item::Tab(TabId(2)))));
    assert!(space.arrange(Item::Tab(TabId(3)), Spot::Before(Item::Tab(TabId(6)))));

    assert_eq!(outline(&space.pinned), "[2 1 [5]]");
    assert_eq!(today(&space), [4, 3, 6]);
}

#[test]
fn folders_reorder_but_never_land_in_today_or_inside_themselves() {
    let mut space = space();
    let original = space.clone();

    assert!(!space.arrange(Item::Folder(FolderId(10)), Spot::Into(FolderId(11))));
    assert!(!space.arrange(Item::Folder(FolderId(11)), Spot::Top(Section::Today)));
    assert!(!space.arrange(
        Item::Folder(FolderId(11)),
        Spot::Before(Item::Tab(TabId(4)))
    ));
    assert!(!space.arrange(Item::Tab(TabId(4)), Spot::Before(Item::Tab(TabId(4)))));
    assert_eq!(space, original);

    assert!(space.arrange(Item::Folder(FolderId(11)), Spot::Top(Section::Pinned)));
    assert_eq!(outline(&space.pinned), "[3] 1 [2]");
}

#[test]
fn tabs_and_folders_move_to_another_space_keeping_their_section() {
    let mut session = Session {
        favorites: Default::default(),
        spaces: vec![space(), Space::new(SpaceId(2), "Home", "Personal")],
        active: Some(SpaceId(1)),
    };

    assert!(session.move_to_space(Item::Tab(TabId(4)), SpaceId(2)));
    assert!(session.move_to_space(Item::Folder(FolderId(11)), SpaceId(2)));
    assert!(!session.move_to_space(Item::Tab(TabId(4)), SpaceId(2)));
    assert!(!session.move_to_space(Item::Tab(TabId(5)), SpaceId(9)));

    let (work, home) = (&session.spaces[0], &session.spaces[1]);
    assert_eq!(today(work), [5, 6]);
    assert_eq!(work.active, Some(TabId(5)));
    assert_eq!(outline(&work.pinned), "1 [2]");
    assert_eq!(today(home), [4]);
    assert_eq!(outline(&home.pinned), "[3]");
}

const SILENT: Audio = Audio {
    playing: false,
    muted: false,
};
const PLAYING_MUTED: Audio = Audio {
    playing: true,
    muted: true,
};

fn activity(visibility: Visibility, audio: Audio, idle_minutes: u32) -> Activity {
    Activity {
        visibility,
        audio,
        unchanged_for: idle_minutes * MINUTE,
    }
}

#[test]
fn only_hidden_silent_tabs_idle_past_the_threshold_fall_asleep() {
    let half_hour = 30 * MINUTE;
    let long = 120;

    assert!(!activity(Visibility::Hidden, SILENT, 29).drowsy(half_hour));
    assert!(activity(Visibility::Hidden, SILENT, 30).drowsy(half_hour));
    assert!(activity(Visibility::Hidden, SILENT, long).drowsy(IDLE_BEFORE_SLEEP));
    assert!(!activity(Visibility::Focused, SILENT, long).drowsy(IDLE_BEFORE_SLEEP));
    assert!(!activity(Visibility::Shown, SILENT, long).drowsy(IDLE_BEFORE_SLEEP));
    assert!(!activity(Visibility::Hidden, PLAYING_MUTED, long).drowsy(IDLE_BEFORE_SLEEP));
}

fn session() -> Session {
    Session {
        spaces: vec![space()],
        active: Some(SpaceId(1)),
        ..Session::default()
    }
}

fn favorite_titles(session: &Session) -> String {
    session
        .active_favorites()
        .iter()
        .map(Tab::title)
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn favorites_move_to_the_slot_they_are_dropped_on() {
    let mut session = session();
    let favorites = ["A", "B", "C", "D"]
        .into_iter()
        .zip(7..)
        .map(|(title, id)| {
            Tab::favorite(
                TabId(id),
                Link {
                    url: format!("https://{title}.example.com/"),
                    title: title.to_owned(),
                },
            )
        })
        .collect();
    session.favorites.insert(Default::default(), favorites);
    assert!(session.reorder_favorite(0, 3));
    assert_eq!(favorite_titles(&session), "B C A D");
    assert!(session.reorder_favorite(3, 0));
    assert_eq!(favorite_titles(&session), "D B C A");
    assert!(session.reorder_favorite(1, 4));
    assert_eq!(favorite_titles(&session), "D C A B");
    assert!(!session.reorder_favorite(2, 2));
    assert!(!session.reorder_favorite(2, 3));
    assert!(!session.reorder_favorite(4, 0));
    assert!(!session.reorder_favorite(0, 5));
    assert_eq!(favorite_titles(&session), "D C A B");
}

#[test]
fn tab_cycling_walks_pinned_then_today_tabs_and_wraps_at_both_ends() {
    let mut space = space();

    assert_eq!(space.cycled(Direction::Forward), Some(TabId(5)));
    assert_eq!(space.cycled(Direction::Backward), Some(TabId(3)));
    space.active = Some(TabId(6));
    assert_eq!(space.cycled(Direction::Forward), Some(TabId(1)));
    space.active = Some(TabId(1));
    assert_eq!(space.cycled(Direction::Backward), Some(TabId(6)));
    space.active = None;
    assert_eq!(space.cycled(Direction::Forward), Some(TabId(1)));
    assert_eq!(space.cycled(Direction::Backward), Some(TabId(6)));
}

#[test]
fn numbered_tabs_count_from_the_top_and_the_last_one_is_always_reachable() {
    let space = space();

    assert_eq!(space.tab_at(Position::Index(0)), Some(TabId(1)));
    assert_eq!(space.tab_at(Position::Index(2)), Some(TabId(3)));
    assert_eq!(space.tab_at(Position::Index(5)), Some(TabId(6)));
    assert_eq!(space.tab_at(Position::Index(7)), None);
    assert_eq!(space.tab_at(Position::Last), Some(TabId(6)));
}

fn closing_active(active: u64) -> Option<u64> {
    let mut space = space();
    space.active = Some(TabId(active));
    space.leave(TabId(active));
    space.remove(TabId(active));
    space.active.map(|id| id.0)
}

#[test]
fn closing_the_active_tab_selects_its_neighbor() {
    assert_eq!(closing_active(5), Some(6));
    assert_eq!(closing_active(4), Some(5));
    assert_eq!(closing_active(6), Some(5));

    let mut space = space();
    space.active = Some(TabId(5));
    space.leave(TabId(6));
    assert_eq!(space.active, Some(TabId(5)));

    let mut alone = Space::new(SpaceId(1), "Work", "Work");
    alone.today.push(tab(7));
    alone.active = Some(TabId(7));
    alone.leave(TabId(7));
    assert_eq!(alone.active, None);
}

#[test]
fn an_empty_space_has_no_tab_to_cycle_or_jump_to() {
    let space = Space::new(SpaceId(1), "Work", "Work");

    assert_eq!(space.cycled(Direction::Forward), None);
    assert_eq!(space.cycled(Direction::Backward), None);
    assert_eq!(space.tab_at(Position::Index(0)), None);
    assert_eq!(space.tab_at(Position::Last), None);
}

#[test]
fn favorite_drag_preserves_active_tab_across_all_sections_and_restore() {
    let mut session = session();
    let id = TabId(4);
    assert!(session.favorite_tab(id, 0));
    assert_eq!(session.active_tab().unwrap().id, id);
    assert_eq!(
        session.active_tab().unwrap().pinned_url(),
        Some(tab(4).url())
    );
    assert_eq!(today(&session.spaces[0]), [5, 6]);
    let mut restored: Session =
        serde_json::from_str(&serde_json::to_string(&session).unwrap()).unwrap();
    assert_eq!(restored, session);
    assert!(restored.place_favorite(0, Spot::Into(FolderId(11))));
    assert_eq!(outline(&restored.spaces[0].pinned), "1 [2 [3 4]]");
    assert!(restored.favorite_tab(id, 0));
    assert!(restored.place_favorite(0, Spot::Top(Section::Today)));
    assert_eq!(restored, self::session());
}

#[test]
fn favorite_drag_keeps_existing_tab_and_rejects_invalid_target_atomically() {
    let mut session = session();
    assert!(session.favorite_tab(TabId(2), 0));
    let before = session.clone();
    assert!(!session.place_favorite(0, Spot::Into(FolderId(99))));
    assert_eq!(session, before);
    assert!(session.place_favorite(0, Spot::Top(Section::Today)));
    assert_eq!(today(&session.spaces[0]), [2, 4, 5, 6]);
    assert!(session.active_favorites().is_empty());
    assert_eq!(session.tabs().count(), 6);
}

#[test]
fn favorite_drag_keeps_its_identity_after_navigation_and_clears_stale_focus() {
    let mut session = session();
    session.spaces.push(Space::new(SpaceId(2), "Other", "Work"));
    let id = TabId(7);
    session.spaces[0].open(tab(7));
    assert!(session.favorite_tab(id, 0));
    assert!(session.place_favorite(0, Spot::Top(Section::Pinned)));
    session.tab_mut(id).unwrap().pane_mut(0).unwrap().url = "https://docs.example/guide".into();
    assert!(session.favorite_tab(id, 0));
    session.active = Some(SpaceId(2));
    assert!(session.activate(id, START));
    assert_eq!(session.active, Some(SpaceId(2)));
    assert_eq!(session.active_tab().unwrap().root_url(), tab(7).url());
    session.active = Some(SpaceId(1));
    assert!(session.place_favorite(0, Spot::After(Item::Tab(TabId(4)))));
    assert_eq!(today(&session.spaces[0]), [4, 7, 5, 6]);
    assert_eq!(session.spaces[1].active, None);
    assert_eq!(session.tab(id).unwrap().url(), "https://docs.example/guide");
    assert_eq!(session.tabs().count(), 7);
}

#[test]
fn sidebar_swipes_stop_at_the_first_and_last_space() {
    let mut session = Session {
        favorites: Default::default(),
        spaces: [7, 2, 5]
            .map(|id| Space::new(SpaceId(id), "Work", "Work"))
            .into(),
        active: Some(SpaceId(7)),
    };
    assert_eq!(session.adjacent_space(Direction::Backward), None);
    assert_eq!(session.adjacent_space(Direction::Forward), Some(SpaceId(2)));
    session.active = Some(SpaceId(5));
    assert_eq!(session.adjacent_space(Direction::Forward), None);
    assert_eq!(
        session.adjacent_space(Direction::Backward),
        Some(SpaceId(2))
    );
    session.spaces.truncate(1);
    session.active = Some(SpaceId(7));
    assert_eq!(session.adjacent_space(Direction::Forward), None);
    assert_eq!(session.adjacent_space(Direction::Backward), None);
}

#[test]
fn closing_a_split_favorite_closes_focus_before_resetting_then_leaving() {
    let mut session = session();
    let id = TabId(4);
    assert!(session.favorite_tab(id, 0));
    let favorite = session.tab_mut(id).unwrap();
    favorite.pane_mut(0).unwrap().url = "https://other.example/article".into();
    favorite.place_pane(PaneSide::Right, tab(7).focused().clone());
    let focus = session.active_tab().unwrap().split_focus().unwrap();
    let closed = session.remove_pane(focus, TabId(8), START).unwrap();
    assert_eq!(closed.url(), tab(7).url());
    let remaining = session.active_tab().unwrap();
    assert_eq!(remaining.split_focus(), None);
    assert_eq!(remaining.url(), "https://other.example/article");
    assert!(matches!(session.close(id), Some(Close::Return(url)) if url.as_str() == tab(4).url()));
    assert_eq!(session.active_tab().unwrap().id, id);
    assert!(matches!(session.close(id), Some(Close::Leave)));
    assert_ne!(session.active_tab().map(|tab| tab.id), Some(id));
    assert!(session.is_favorite(id));
}

#[test]
fn closing_a_dragged_favorite_leaves_it_available_and_unbookmarking_unpins_it() {
    let mut session = session();
    let id = TabId(1);
    assert!(session.activate(id, START));
    assert!(session.favorite_tab(id, 0));
    session.tab_mut(id).unwrap().pane_mut(0).unwrap().url = "https://other.example/".into();
    assert!(
        matches!(session.close(id),Some(magpie::storage::session::Close::Return(url)) if url.as_str()==tab(1).url())
    );
    assert_eq!(session.active_tab().unwrap().url(), tab(1).url());
    assert!(matches!(
        session.close(id),
        Some(magpie::storage::session::Close::Leave)
    ));
    assert_eq!(session.spaces[0].active, Some(TabId(4)));
    assert!(session.unbookmark(SpaceId(1), 0));
    assert_eq!(session.spaces[0].section(id), Some(Section::Today));
    assert_eq!(session.tab(id).unwrap().pinned_url(), None);
}
