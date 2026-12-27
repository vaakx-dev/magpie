use super::*;
use crate::storage::session::SpaceId;
use crate::ui::{self, find::CloseFind, quick_window::QuickWindow, session::Partner};
use crate::{storage::permissions::Permissions, webview::Environment, zoom::Zooms};
use gpui::Application;
use std::{cell::RefCell, sync::Arc};

fn exercise_peek(
    browser: &mut Browser,
    window: &mut Window,
    cx: &mut Context<Browser>,
) -> gpui::WeakEntity<WebView> {
    let parent = Url::parse("https://example.org/").unwrap();
    let url = parent.join("next").unwrap();
    browser.open_in_new_tab(parent, cx);
    let original = browser.active_view().unwrap().clone();
    let before = browser.store.session.clone();
    browser.link_click(&original, &url, true, false, cx);
    let preview = browser.active_view().unwrap().clone();
    assert_ne!(preview, original);
    assert_eq!(preview.read(cx).profile(), original.read(cx).profile());
    assert_eq!(browser.page_visibility(), Visibility::Focused);
    browser.open_find(&Find, window, cx);
    assert_eq!(browser.page_visibility(), Visibility::Shown);
    browser.close_find(&CloseFind, window, cx);
    browser.edit_address(window, cx);
    assert_eq!(browser.page_visibility(), Visibility::Shown);
    browser.stop_editing_address(cx);
    let dismissed = preview.downgrade();
    drop(preview);
    browser.dismiss_topmost(&ui::Dismiss, window, cx);
    assert_eq!(browser.active_view(), Some(&original));
    assert_eq!(browser.store.session, before);
    browser.open_link(&original, &url, crate::config::desktop::Click::Peek, cx);
    let expanded = browser.active_view().unwrap().clone();
    browser.expand_preview(cx);
    assert!(browser.preview.is_none());
    assert_eq!(browser.active_view(), Some(&expanded));
    assert_eq!(browser.current().today.len(), 2);
    browser.link_click(&expanded, &url, true, false, cx);
    let split = browser.active_view().unwrap().clone();
    browser.split_with(Partner::Preview, cx);
    assert!(browser.preview.is_none());
    assert_eq!(browser.active_view(), Some(&split));
    assert_eq!(
        browser.shown_views().collect::<Vec<_>>(),
        vec![&expanded, &split]
    );
    assert_eq!(browser.current().today.len(), 2);
    dismissed
}

fn exercise_handoff(store: Store, cx: &mut App) {
    let main = window::open(store, |_, _, _| {}, cx).unwrap();
    let address = "https://example.org/path?query=one#anchor";
    ui::handoff::deliver(&[address.into()], cx);
    assert_eq!(cx.windows().len(), 1);
    let before = main
        .update(cx, |browser, _, _| {
            assert_eq!(
                browser.current().active_tab().unwrap().focused().url,
                address
            );
            browser.config.settings.general.quick_window = Switch::On;
            browser.store.session.clone()
        })
        .unwrap();
    let external = "https://example.org/another";
    ui::handoff::deliver(&[external.into()], cx);
    let quick = cx
        .windows()
        .into_iter()
        .find_map(|w| w.downcast::<QuickWindow>())
        .unwrap();
    quick
        .update(cx, |quick, window, cx| {
            quick.promote(SpaceId(99), window, cx)
        })
        .unwrap();
    assert_eq!(main.read(cx).unwrap().store.session, before);
    let target = before.spaces[1].id;
    quick
        .update(cx, |quick, window, cx| quick.promote(target, window, cx))
        .unwrap();
    assert!(quick.read(cx).is_err());
    let session = &main.read(cx).unwrap().store.session;
    assert_eq!(session.active, Some(target));
    assert_eq!(session.spaces[0], before.spaces[0]);
    assert_eq!(
        session
            .active_space()
            .unwrap()
            .active_tab()
            .unwrap()
            .focused()
            .url,
        external
    );
    main.update(cx, |_, window, _| window.remove_window())
        .unwrap();
}

#[test]
fn private_peek_and_external_handoff_keep_separate_live_pages() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().to_owned();
    Application::new().with_assets(ui::Assets).run(move |cx| {
        let store = Store::open(&path).unwrap();
        let keyring = ui::keyring(&path, cx);
        let updater = ui::updater(&path, cx);
        cx.set_global(window::Shared {
            environment: Environment::new(&path.join("pages"), Default::default()),
            shield: Arc::new(ui::shield(&store)),
            zooms: Rc::new(RefCell::new(Zooms::open(&path, store.writer().clone()))),
            permissions: Rc::new(RefCell::new(Permissions::open(&path))),
            backdrops: Rc::default(),
            keyring,
            updater,
            config_folder: path,
        });
        let main = store.session.clone();
        let handle = window::open(store.new_private_window(), |_, _, _| {}, cx).unwrap();
        let dismissed = handle.update(cx, exercise_peek).unwrap();
        assert!(dismissed.upgrade().is_none());
        handle
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
        assert_eq!(store.session, main);
        exercise_handoff(store, cx);
        cx.quit();
    });
}
