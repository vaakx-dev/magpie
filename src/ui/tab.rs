use std::time::Duration;

use gpui::{App, Context, Div, ElementId, MouseButton, Stateful, Svg, div, prelude::*, px, rgba};

use super::{
    browser::Browser,
    surface::{CONTROL_CORNER_PX, Colors},
};
use crate::storage::session::TabId;

const ASLEEP_OPACITY: f32 = 0.55;
pub(super) const ROW_BUTTON_PX: f32 = 20.0;

pub fn row_button(id: impl Into<ElementId>, icon: Svg, colors: &Colors) -> Stateful<Div> {
    let overlay = colors.overlay;
    div()
        .id(id)
        .size(px(ROW_BUTTON_PX))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(CONTROL_CORNER_PX))
        .hover(move |button| button.bg(rgba(overlay)))
        .child(icon)
}

impl Browser {
    pub(super) fn rest(&mut self, cx: &mut Context<Self>) {
        let hibernation = self.settings().general.hibernation.clone();
        let eligible = self
            .store
            .session
            .spaces
            .iter()
            .flat_map(|space| space.tabs())
            .filter(|tab| !tab.keep_loaded)
            .filter_map(|tab| self.live.get(&tab.id));
        for pane in eligible.flatten() {
            let host = pane
                .view
                .read(cx)
                .url()
                .and_then(|url| url.host_str().map(str::to_owned));
            if let Some(idle) = hibernation.idle_for(host.as_deref()) {
                pane.view.update(cx, |view, cx| view.rest(idle, cx));
            }
        }
    }

    pub(super) fn can_sleep(&self, id: TabId, cx: &App) -> bool {
        if self.current().active == Some(id)
            || self.current().tab(id).is_none_or(|tab| tab.keep_loaded)
        {
            return false;
        }
        let Some(panes) = self.live.get(&id) else {
            return false;
        };
        panes.iter().any(|pane| {
            let view = pane.view.read(cx);
            !view.asleep() && !view.audio().playing
        })
    }

    pub(super) fn toggle_keep_loaded(&mut self, id: TabId, cx: &mut Context<Self>) {
        let Some(tab) = self.current_mut().tab_mut(id) else {
            return;
        };
        tab.keep_loaded = !tab.keep_loaded;
        if tab.keep_loaded {
            self.wake(id, cx);
        }
        self.save_session();
        cx.notify();
    }

    pub(super) fn sleep_tab(&mut self, id: TabId, cx: &mut Context<Self>) {
        if !self.can_sleep(id, cx) {
            return;
        }
        let Some(panes) = self.live.get(&id) else {
            return;
        };
        for pane in panes {
            pane.view
                .update(cx, |view, cx| view.rest(Duration::ZERO, cx));
        }
    }

    pub(super) fn reload_tab(&mut self, id: TabId, cx: &mut Context<Self>) {
        let Some(panes) = self.live.get(&id) else {
            self.activate(id, cx);
            return;
        };
        for pane in panes {
            pane.view.update(cx, |view, cx| view.reload(cx));
        }
    }

    pub(super) fn asleep(&self, id: TabId, cx: &App) -> bool {
        self.live
            .get(&id)
            .is_none_or(|panes| panes.iter().all(|pane| pane.view.read(cx).asleep()))
    }

    pub(super) fn tab_slot(
        &self,
        slot: Stateful<Div>,
        id: TabId,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        slot.when(self.asleep(id, cx), |slot| slot.opacity(ASLEEP_OPACITY))
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(move |browser, _, _, cx| browser.close(id, cx)),
            )
    }
}
