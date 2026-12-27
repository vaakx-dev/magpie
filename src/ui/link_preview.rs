use super::{browser::Browser, surface::text_button};
use crate::{
    config::desktop::Click,
    storage::session::Pane,
    webview::{self, Visibility, WebView},
};
use gpui::{Context, Div, Entity, div, prelude::*, px, rgba};
use url::Url;

impl Browser {
    pub(super) fn link_click(
        &mut self,
        view: &Entity<WebView>,
        url: &Url,
        shift: bool,
        middle: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.shown_views().any(|shown| shown == view) {
            return;
        }
        let action = self.settings().desktop.input.resolve(shift, middle);
        match action {
            Click::Peek => {
                let page = Pane {
                    url: url.to_string(),
                    title: String::new(),
                };
                let profile = view.read(cx).profile().clone();
                self.preview = Some(self.pane(&page, &profile, Default::default(), cx));
                cx.notify();
            }
            Click::Split => {
                self.preview = None;
                self.open_in_split(url, cx);
            }
            Click::Foreground => self.open_in_new_tab(url.clone(), cx),
            Click::Background => self.open_in_background(url.clone(), cx),
        }
    }

    pub(super) fn dismiss_preview(&mut self, cx: &mut Context<Self>) {
        self.preview = None;
        cx.notify();
    }

    pub(super) fn preview_card(&self, cx: &mut Context<Self>) -> Option<Div> {
        let view = self.preview.as_ref()?.view.clone();
        let colors = self.colors();
        let url = view.read(cx).url().cloned()?;
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .p_2()
            .child("Peek")
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .child(url.origin().ascii_serialization()),
            )
            .child(text_button("preview-open", "Open in tab", colors).on_click(
                cx.listener(move |browser, _, _, cx| browser.open_in_new_tab(url.clone(), cx)),
            ))
            .child(
                text_button("preview-close", "Done", colors)
                    .on_click(cx.listener(|browser, _, _, cx| browser.dismiss_preview(cx))),
            );
        let visibility = if self.popover.is_some() || self.palette.is_some() {
            Visibility::Shown
        } else {
            Visibility::Focused
        };
        view.update(cx, |view, cx| view.show(visibility, cx));
        Some(
            div()
                .flex_1()
                .h_full()
                .p(px(24.))
                .flex()
                .flex_col()
                .bg(rgba(colors.frame))
                .child(header)
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(webview::surface(view.clone(), self.cutouts.clone(), 8.))
                        .child(self.top_overlays(None, Some(&view), cx)),
                ),
        )
    }
}
