use gpui::{Context, Window, div, prelude::*, px, rgba};

use super::{
    browser::Browser,
    frame::{self, Flow},
};

pub const TOP_BAR_HEIGHT_PX: f32 = 36.0;
const ADDRESS_WIDTH_PX: f32 = 560.0;
const ADDRESS_MAX_WIDTH_PX: f32 = 760.0;

impl Browser {
    pub(super) fn top_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let tabs = self
            .store
            .session
            .visible_tabs()
            .map(|tab| {
                let id = tab.id;
                let active = self.current().active == Some(id);
                div()
                    .id(("top-tab", id.0))
                    .w(px(176.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .rounded_md()
                    .px_2()
                    .cursor_pointer()
                    .when(active, |tab| tab.bg(rgba(colors.row_active)))
                    .hover(move |tab| tab.bg(rgba(colors.row_hover)))
                    .on_click(cx.listener(move |browser, _, _, cx| browser.activate(id, cx)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(super::sidebar::tab_title(tab)),
                    )
                    .child(
                        super::toolbar::icon_button(
                            ("close-top", id.0),
                            super::icon::Icon::X,
                            colors,
                        )
                        .on_click(cx.listener(move |browser, _, _, cx| {
                            cx.stop_propagation();
                            browser.close(id, cx);
                        })),
                    )
            })
            .collect::<Vec<_>>();
        div()
            .h(px(TOP_BAR_HEIGHT_PX))
            .flex_none()
            .flex()
            .items_center()
            .px_1()
            .child(
                div()
                    .id("top-tabs")
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .gap_1()
                    .overflow_x_scroll()
                    .children(tabs),
            )
            .child(
                super::toolbar::icon_button("new-top-tab", super::icon::Icon::Plus, colors)
                    .on_click(cx.listener(|browser, _, window, cx| {
                        browser.new_tab(&super::NewTab, window, cx)
                    })),
            )
    }

    pub(super) fn top_bar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let address = self
            .address_bar(cx)
            .flex_grow()
            .flex_shrink()
            .flex_basis(px(ADDRESS_WIDTH_PX))
            .max_w(px(ADDRESS_MAX_WIDTH_PX))
            .min_w_0();
        let leading = [
            self.navigation(cx).into_any_element(),
            frame::drag().into_any_element(),
            address.into_any_element(),
            frame::drag().into_any_element(),
        ];
        let trailing = [
            self.sidebar_button(cx).into_any_element(),
            self.menu_button(cx).into_any_element(),
        ];
        let content = leading
            .into_iter()
            .chain(self.private_badge())
            .chain(self.quick_actions(cx).map(IntoElement::into_any_element))
            .chain(trailing)
            .collect();
        let placement = self.layout().controls;
        let controls = frame::controls(placement, Flow::Row, self.colors(), window);
        frame::bar(placement.side, controls, content)
            .h(px(TOP_BAR_HEIGHT_PX))
            .flex_none()
            .px_1()
    }
}
