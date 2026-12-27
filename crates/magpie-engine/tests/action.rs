use std::collections::HashSet;

use ActionId::*;
use Surface::{BurgerMenu, QuickBar, Toolbar};
use magpie_engine::action::*;

const PHONE: Host = Host::Android {
    toolbar_available_dp: 192,
};

#[test]
fn stable_ids_are_unique_and_resolve_to_their_own_action() {
    let mut seen = HashSet::new();
    for &action in ActionId::ALL {
        let id = action.spec().id;
        assert!(seen.insert(id), "duplicate {id}");
        assert_eq!(ActionId::parse(id), Some(action));
    }
}

#[test]
fn every_preset_exposes_recovery_routes_on_both_hosts() {
    for host in [PHONE, Host::Desktop] {
        for preset in [
            Preset::Magpie,
            Preset::Minimal,
            Preset::Power,
            Preset::Classic,
            Preset::Zen,
        ] {
            let layout = preset.layout(host).unwrap();
            let visible = layout.project(host).unwrap();
            assert!(visible.toolbar.contains(&Menu));
            assert!(visible.compact_grid.contains(&Customize));
            assert!(
                visible.toolbar.contains(&Tabs)
                    || visible.quick_bar.contains(&Tabs)
                    || visible.compact_grid.contains(&Tabs)
            );
            let all: HashSet<_> = visible
                .toolbar
                .iter()
                .chain(&visible.quick_bar)
                .chain(&visible.compact_grid)
                .chain(&visible.inline_rows)
                .collect();
            assert_eq!(all.len(), layout.slots().len());
        }
    }
}

#[test]
fn transfer_preserves_identity_and_missing_anchors_append() {
    let mut layout = Preset::Minimal.layout(PHONE).unwrap();
    let slot_id = |layout: &Layout, action: ActionId| {
        layout
            .slots()
            .iter()
            .find(|slot| slot.action == action.spec().id)
            .unwrap()
            .id
            .clone()
    };
    let original = slot_id(&layout, Share);
    let tabs = slot_id(&layout, Tabs);
    layout.transfer(PHONE, Share, Toolbar, Some(&tabs)).unwrap();
    let projected = layout.project(PHONE).unwrap();
    assert_eq!(projected.toolbar, [Tabs, Share, Menu]);
    assert_eq!(projected.quick_bar, [Back, Reload]);
    layout
        .transfer(PHONE, Share, BurgerMenu, Some("missing"))
        .unwrap();
    let projected = layout.project(PHONE).unwrap();
    assert_eq!(projected.toolbar, [Tabs, Menu]);
    assert_eq!(projected.compact_grid.last(), Some(&Share));
    layout.transfer(PHONE, Share, QuickBar, None).unwrap();
    let projected = layout.project(PHONE).unwrap();
    assert_eq!(projected.quick_bar, [Share, Back, Reload]);
    assert!(!projected.compact_grid.contains(&Share));
    assert_eq!(slot_id(&layout, Share), original);
}

#[test]
fn edit_rejects_one_dp_short_and_fifth_button_without_mutating_layout() {
    let mut layout = Preset::Minimal.layout(PHONE).unwrap();
    let original = layout.clone();
    let tight = Host::Android {
        toolbar_available_dp: 143,
    };
    assert_eq!(
        layout.transfer(tight, Share, Toolbar, None),
        Err(LayoutError::ToolbarFull { capacity: 2 })
    );
    assert_eq!(layout, original);
    layout
        .transfer(
            Host::Android {
                toolbar_available_dp: 144,
            },
            Share,
            Toolbar,
            None,
        )
        .unwrap();
    layout.transfer(PHONE, Find, Toolbar, None).unwrap();
    let wide = Host::Android {
        toolbar_available_dp: 480,
    };
    assert_eq!(
        layout.transfer(wide, Reload, Toolbar, None),
        Err(LayoutError::ToolbarFull { capacity: 4 })
    );
}

#[test]
fn resize_keeps_menu_visible_and_spills_optional_buttons_in_order_temporarily() {
    let layout = Preset::Magpie.layout(PHONE).unwrap();
    let narrow = Host::Android {
        toolbar_available_dp: 48,
    };
    let projected = layout.project(narrow).unwrap();
    assert_eq!(projected.toolbar, [Menu]);
    assert_eq!(&projected.compact_grid[..3], &[NewTab, Reader, Tabs]);
    assert_eq!(
        layout.project(PHONE).unwrap().toolbar,
        [NewTab, Reader, Tabs, Menu]
    );
}

#[test]
fn recovery_actions_cannot_be_removed_or_hidden_behind_their_own_menu() {
    let mut layout = Preset::Classic.layout(PHONE).unwrap();
    for action in [Menu, Tabs, Customize] {
        let mut slots = layout.slots().to_vec();
        slots.retain(|slot| slot.action != action.spec().id);
        assert_eq!(
            Layout::validate(PHONE, slots),
            Err(LayoutError::MissingRoute(action))
        );
    }
    assert_eq!(
        layout.transfer(PHONE, Menu, BurgerMenu, None),
        Err(LayoutError::Unsupported(Menu, BurgerMenu))
    );
}

#[test]
fn compact_grid_never_swallows_stepper_or_multi_step_rows() {
    let mut layout = Preset::Magpie.layout(PHONE).unwrap();
    let projected = layout.project(PHONE).unwrap();
    assert_eq!(projected.inline_rows, [TextSize, AddTo]);
    assert_eq!(
        projected.compact_grid,
        [Share, Find, Bookmarks, Settings, Customize]
    );
    assert_eq!(
        layout.transfer(PHONE, TextSize, QuickBar, None),
        Err(LayoutError::Unsupported(TextSize, QuickBar))
    );
}

#[test]
fn unknown_slots_round_trip_without_using_touch_space_or_rendering() {
    let base = Preset::Magpie.layout(PHONE).unwrap();
    let mut slots = base.slots().to_vec();
    let future = Slot {
        id: "extra".into(),
        surface: Toolbar,
        action: "future.translate".into(),
    };
    slots.push(future.clone());
    let mut layout = Layout::validate(PHONE, slots).unwrap();
    assert_eq!(layout.project(PHONE), base.project(PHONE));
    layout.transfer(PHONE, Back, BurgerMenu, None).unwrap();
    assert!(layout.slots().contains(&future));
}

#[test]
fn duplicate_actions_and_slot_ids_are_independently_rejected() {
    let layout = Preset::Zen.layout(PHONE).unwrap();
    let mut slots = layout.slots().to_vec();
    let id = slots[0].id.clone();
    slots.push(Slot {
        id: id.clone(),
        action: "page.share".into(),
        surface: QuickBar,
    });
    assert_eq!(
        Layout::validate(PHONE, slots),
        Err(LayoutError::DuplicateSlot(id))
    );
    let mut slots = layout.slots().to_vec();
    slots.push(Slot {
        id: "more".into(),
        action: "nav.back".into(),
        surface: QuickBar,
    });
    assert_eq!(
        Layout::validate(PHONE, slots),
        Err(LayoutError::DuplicateAction("nav.back".into()))
    );
}

fn binding(action: ActionId, trigger: Trigger) -> Binding {
    Binding {
        context: Context::Page,
        trigger,
        action: action.spec().id.to_owned(),
    }
}

#[test]
fn gesture_and_shortcut_collisions_are_contextual_and_case_insensitive() {
    let key = |letter: &str| Trigger::Key {
        modifiers: [Modifier::Ctrl, Modifier::Shift].into(),
        key: letter.into(),
    };
    let swipe = Trigger::Gesture(Gesture::SwipeDown);
    for (first, second) in [(swipe.clone(), swipe), (key("r"), key("R"))] {
        let mut bindings = [binding(Reader, first), binding(Reload, second.clone())];
        assert_eq!(
            validate_bindings(PHONE, &bindings),
            Err(BindingError::Conflict(Context::Page, second))
        );
        bindings[1].context = Context::Tab;
        assert_eq!(validate_bindings(PHONE, &bindings), Ok(()));
    }
}

#[test]
fn shake_only_accepts_android_error_reporting_and_is_device_wide() {
    let shake = |action| binding(action, Trigger::Gesture(Gesture::Shake));
    assert_eq!(validate_bindings(PHONE, &[shake(ReportError)]), Ok(()));
    assert_eq!(
        validate_bindings(PHONE, &[shake(NewTab)]),
        Err(BindingError::ReservedShake)
    );
    assert_eq!(
        validate_bindings(Host::Desktop, &[shake(ReportError)]),
        Err(BindingError::ReservedShake)
    );
    let mut other = shake(ReportError);
    other.context = Context::Browser;
    assert!(matches!(
        validate_bindings(PHONE, &[other, shake(ReportError)]),
        Err(BindingError::Conflict(..))
    ));
}
