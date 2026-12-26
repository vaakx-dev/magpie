use magpie::{
    config::{
        Settings,
        desktop::{Action, Block, Chrome, Click, Input, Shift},
    },
    storage::{
        Store,
        permissions::Origin,
        profile::ProfileId,
        zapper::{Edit, valid},
    },
};

#[test]
fn desktop_round_trip_clamps_geometry_and_remembers_chrome() {
    let mut settings = Settings::default();
    assert_eq!(settings.layout.chrome(), Chrome::Left);
    assert_eq!(
        (settings.desktop.inset(), settings.desktop.radius()),
        (6, 8)
    );
    settings.set("desktop", r#"{"inset":-8,"radius":200}"#);
    assert_eq!(
        (settings.desktop.inset(), settings.desktop.radius()),
        (0, 16)
    );
    settings.desktop.geometry(90, -1);
    settings.desktop.blocks.toggle(Block::Player);
    settings.desktop.blocks.move_by(Block::Today, -2);
    settings.desktop.input.shift = Shift::Split;
    settings
        .desktop
        .input
        .keys
        .insert("ctrl-f".into(), "alt-f".into());
    for mode in [Chrome::Right, Chrome::Top, Chrome::Zen, Chrome::Left] {
        settings.layout.set_chrome(mode);
        let loaded = Settings::parse(&settings.text());
        assert_eq!(loaded.layout.chrome(), mode);
        assert_eq!((loaded.desktop.inset(), loaded.desktop.radius()), (12, 0));
        assert_eq!(loaded.desktop, settings.desktop);
    }
}

#[test]
fn desktop_actions_have_one_location_after_moves_and_duplicate_input() {
    let mut settings = Settings::parse(r#"desktop={"actions":[["Reader",true],["Reader",false]]}"#);
    for quick in [true, false, true] {
        let actions = &mut settings.desktop.actions;
        let reader = actions
            .entries()
            .filter(|(id, _)| *id == Action::Reader)
            .collect::<Vec<_>>();
        assert_eq!(reader, [(Action::Reader, quick)]);
        assert!(actions.entries().any(|(id, _)| id == Action::Settings));
        actions.move_by(Action::Reader, 1);
        actions.toggle(Action::Reader);
        settings = Settings::parse(&settings.text());
    }
}

#[test]
fn desktop_middle_click_wins_over_shift_and_ctrl_is_background() {
    let mut input = Input::default();
    assert_eq!(input.resolve(true, false), Click::Peek);
    assert_eq!(input.resolve(true, true), Click::Background);
    input.middle_foreground = true;
    for (shift, expected) in [
        (Shift::Split, Click::Split),
        (Shift::Background, Click::Background),
    ] {
        input.shift = shift;
        assert_eq!(input.resolve(true, false), expected);
        assert_eq!(input.resolve(false, false), Click::Background);
        assert_eq!(input.resolve(true, true), Click::Foreground);
    }
}

#[test]
fn desktop_zapper_rejects_css_and_unbounded_selectors() {
    assert!(valid("#newsletter"));
    assert!(valid("#feed>article:nth-of-type(2)"));
    for invalid in [
        "",
        "*",
        "html",
        "#x,body",
        "#x{color:red}",
        "#x\\22",
        "input:nth-of-type(1)",
        "p:nth-of-type(0)",
        "div:nth-of-type(1)>*",
        "#x:has(p)",
    ] {
        assert!(!valid(invalid), "{invalid}");
    }
    assert!(!valid(&format!("#{}", "a".repeat(512))));
}

#[test]
fn desktop_zapper_undo_reset_and_private_isolation_survive_restart() {
    let dir = tempfile::tempdir().unwrap();
    let site = Origin::parse("https://news.example/article").unwrap();
    let other = Origin::parse("https://news.example:8443/").unwrap();
    let profile = ProfileId::default();
    {
        let store = Store::open(dir.path()).unwrap();
        let private = store.new_private_window();
        assert!(private.change_selectors(&profile, &site, Edit::Hide("#private".into())));
        assert!(!store.change_selectors(&profile, &site, Edit::Hide("#a,body".into())));
        assert!(store.change_selectors(&profile, &site, Edit::Hide("#a".into())));
        assert!(!store.change_selectors(&profile, &site, Edit::Hide("#a".into())));
        assert!(
            store
                .new_window()
                .change_selectors(&profile, &site, Edit::Hide("#b".into()))
        );
        assert!(store.change_selectors(&profile, &site, Edit::Undo));
        assert_eq!(private.selectors(&profile, &site), ["#private"]);
        store.flush().unwrap();
    }
    let loaded = Store::open(dir.path()).unwrap();
    assert_eq!(loaded.selectors(&profile, &site), ["#a"]);
    assert!(loaded.selectors(&profile, &other).is_empty());
    assert!(loaded.change_selectors(&profile, &site, Edit::Reset));
    loaded.flush().unwrap();
    assert!(
        Store::open(dir.path())
            .unwrap()
            .selectors(&profile, &site)
            .is_empty()
    );
}
