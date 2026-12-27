use gpui::{App, WindowHandle};

use super::{browser::Browser, quick_window};
use crate::{config::Switch, instance::Instance, role::Role, webview};
use url::Url;

fn shared_window(handle: &WindowHandle<Browser>, cx: &App) -> bool {
    handle
        .read(cx)
        .is_ok_and(|browser| !browser.store.role().private())
}

fn target(cx: &App) -> Option<WindowHandle<Browser>> {
    let browsers: Vec<WindowHandle<Browser>> = cx
        .windows()
        .into_iter()
        .filter_map(|handle| handle.downcast())
        .collect();
    let active = cx
        .active_window()
        .and_then(|handle| handle.downcast::<Browser>())
        .filter(|handle| shared_window(handle, cx));
    active
        .or_else(|| {
            browsers
                .iter()
                .find(|handle| shared_window(handle, cx))
                .copied()
        })
        .or_else(|| browsers.first().copied())
}

fn quick_link(setting: Switch, role: Role, address: &str) -> Option<Url> {
    if !setting.on() || role.private() {
        return None;
    }
    Url::parse(address).ok().filter(webview::web)
}

pub(super) fn deliver(addresses: &[String], cx: &mut App) {
    let Some(handle) = target(cx) else {
        return;
    };
    let Ok(browser) = handle.read(cx) else { return };
    let setting = browser.settings().general.quick_window;
    let role = browser.store.role();
    let mut tabs = Vec::new();
    for address in addresses {
        if let Some(url) = quick_link(setting, role, address) {
            match quick_window::open(handle, url, cx) {
                Ok(()) => continue,
                Err(error) => eprintln!("magpie: could not open Quick Window: {error}"),
            }
        }
        tabs.push(address.clone());
    }
    if tabs.is_empty() && !addresses.is_empty() {
        return;
    }
    handle
        .update(cx, |browser, window, cx| {
            browser.open_addresses(&tabs, cx);
            window.activate_window();
        })
        .ok();
}

pub(super) fn receive(instance: Instance, cx: &mut App) {
    let mut listener = match instance.listen() {
        Ok(listener) => listener,
        Err(error) => {
            return eprintln!("magpie: could not listen for links from new launches: {error}");
        }
    };
    cx.spawn(async move |cx| {
        while let Some(addresses) = listener.next().await {
            cx.update(|cx| deliver(&addresses, cx)).ok();
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_window_only_intercepts_opted_in_external_web_links() {
        let address = "https://example.org/path?q=one#anchor";
        assert_eq!(
            quick_link(Switch::On, Role::Primary, address)
                .unwrap()
                .as_str(),
            address
        );
        assert_eq!(quick_link(Switch::Off, Role::Primary, address), None);
        assert_eq!(quick_link(Switch::On, Role::Private, address), None);
        assert_eq!(
            quick_link(Switch::On, Role::Secondary, "magpie://settings"),
            None
        );
        assert_eq!(quick_link(Switch::On, Role::Primary, "search words"), None);
    }
}
