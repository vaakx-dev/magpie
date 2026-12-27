use super::{
    browser::Browser,
    icon::Icon,
    session::{Pane, Partner},
    site::connection_icon,
    surface::{self, Colors, PANEL_CORNER_PX, text_button},
    toolbar::icon_button,
};
use crate::{
    config::desktop::Click,
    storage::{
        clock::Epoch,
        session::{self, Tab},
    },
    webview::{self, WebView},
};
use gpui::{
    App, ClipboardItem, Context, Div, Entity, MouseButton, ObjectFit, div, img, prelude::*, px,
    rgba,
};
use url::Url;

pub(super) fn identity(url: &Url, colors: &Colors) -> Div {
    let icon = connection_icon(url).unwrap_or(Icon::Globe);
    let address = url
        .host_str()
        .map(|_| &url[url::Position::BeforeHost..url::Position::AfterPort])
        .unwrap_or(url.scheme());
    div()
        .flex()
        .items_center()
        .gap_2()
        .min_w_0()
        .flex_1()
        .child(icon.tinted(rgba(colors.muted)).size(px(14.)))
        .child(div().truncate().child(address.to_owned()))
}

pub(super) fn copy_url(url: &Url, colors: &Colors) -> impl IntoElement {
    let address = url.to_string();
    text_button("copy-url", "Copy URL", colors).on_click(move |_, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(address.clone()));
    })
}

impl Browser {
    pub(super) fn link_click(
        &mut self,
        view: &Entity<WebView>,
        url: &Url,
        shift: bool,
        middle: bool,
        cx: &mut Context<Self>,
    ) {
        let action = self.settings().desktop.input.resolve(shift, middle);
        self.open_link(view, url, action, cx);
    }

    pub(super) fn open_link(
        &mut self,
        view: &Entity<WebView>,
        url: &Url,
        action: Click,
        cx: &mut Context<Self>,
    ) {
        if !self.shown_views().any(|shown| shown == view) {
            return;
        }
        match action {
            Click::Peek => self.open_preview(view, url, cx),
            Click::Split => self.open_in_split(url, cx),
            Click::Foreground => self.open_in_new_tab(url.clone(), cx),
            Click::Background => self.open_in_background(url.clone(), cx),
        }
    }

    fn open_preview(&mut self, view: &Entity<WebView>, url: &Url, cx: &mut Context<Self>) {
        let page = session::Pane {
            url: url.to_string(),
            title: String::new(),
        };
        let profile = view.read(cx).profile().clone();
        self.preview = Some(self.pane(&page, &profile, Default::default(), cx));
        cx.notify();
    }

    pub(super) fn dismiss_preview(&mut self, cx: &mut Context<Self>) {
        self.preview = None;
        cx.notify();
    }

    pub(super) fn take_preview(&mut self, cx: &App) -> Option<(session::Pane, Pane)> {
        let view = self.preview.as_ref()?.view.read(cx);
        let page = session::Pane {
            url: view.url()?.to_string(),
            title: view.title().to_string(),
        };
        Some((page, self.preview.take()?))
    }

    pub(super) fn expand_preview(&mut self, cx: &mut Context<Self>) {
        let Some((page, pane)) = self.take_preview(cx) else {
            return;
        };
        let id = self.store.next_tab_id();
        self.current_mut().open(Tab::new(id, page, Epoch::now()));
        self.live.insert(id, vec![pane]);
        self.activate(id, cx);
    }

    pub(super) fn preview_card(&self, cx: &mut Context<Self>) -> Option<Div> {
        let view = self.preview.as_ref()?.view.clone();
        let colors = surface::colors(self.scheme());
        let url = view.read(cx).url()?.clone();
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .p_2()
            .text_sm()
            .child("Peek")
            .child(identity(&url, colors))
            .child(copy_url(&url, colors))
            .child(
                text_button("preview-split", "Open in Split View", colors).on_click(
                    cx.listener(|browser, _, _, cx| browser.split_with(Partner::Preview, cx)),
                ),
            )
            .child(
                text_button("preview-open", "Expand to Tab", colors)
                    .on_click(cx.listener(|browser, _, _, cx| browser.expand_preview(cx))),
            )
            .child(
                icon_button("preview-close", Icon::X, colors)
                    .on_click(cx.listener(|browser, _, _, cx| browser.dismiss_preview(cx))),
            );
        let card = surface::surface(colors)
            .rounded(px(PANEL_CORNER_PX))
            .overflow_hidden()
            .size_full()
            .max_w(px(1140.))
            .max_h(px(840.))
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.cutouts.see_through(0.).flex_none().child(header))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(webview::surface(
                        view.clone(),
                        self.cutouts.clone(),
                        PANEL_CORNER_PX,
                    ))
                    .child(self.top_overlays(None, Some(&view), cx)),
            );
        let image = self
            .current()
            .active_tab()
            .and_then(|tab| self.thumbnails.image(&tab.focused().url));
        Some(
            div()
                .relative()
                .flex_1()
                .h_full()
                .overflow_hidden()
                .children(image.map(|image| {
                    img(image)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                }))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(px(32.))
                        .bg(rgba(colors.scrim))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|browser, _, _, cx| browser.dismiss_preview(cx)),
                        )
                        .child(card),
                ),
        )
    }
}
