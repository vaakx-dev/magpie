use std::{cell::Cell, collections::BTreeSet, mem, rc::Rc};

use crate::config::{Choosable, shield};
use gpui::{
    AnyElement, Bounds, ClickEvent, Context, Div, ElementId, Entity, FontWeight, Pixels, Point,
    SharedString, Stateful, Window, anchored, div, point, prelude::*, px, rgba,
};
use magpie_engine::blocker::Preset;
use url::Url;

use super::{
    badge::{brand_badge, pill},
    browser::{Browser, Popover},
    icon::Icon,
    menu::{divider, heading, line},
    permission::icon,
    surface::{CONTROL_CORNER_PX, PANEL_CORNER_PX, panel, text_button},
};
use crate::{
    internal::Page,
    locale::Text,
    storage::permissions::{Kind, Origin, State},
    webview::WebView,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Security {
    Secure,
    NotSecure,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Overview,
    ConfirmClear,
}

#[derive(Clone, Default)]
pub struct Anchor(Rc<Cell<Bounds<Pixels>>>);

pub struct Info {
    position: Point<Pixels>,
    stage: Stage,
}

struct Setting {
    origin: Origin,
    kind: Kind,
    state: State,
}

const WIDTH_PX: f32 = 320.0;
const ICON_PX: f32 = 14.0;
const LOCK_PX: f32 = 22.0;
const SPACING_PX: f32 = 6.0;
const WINDOW_MARGIN_PX: f32 = 8.0;
const CHOICE_HEIGHT_PX: f32 = 22.0;
const CHOICES_PADDING_PX: f32 = 2.0;
const CHOICE_CORNER_PX: f32 = CONTROL_CORNER_PX - CHOICES_PADDING_PX;

fn security(url: &Url) -> Option<Security> {
    match url.scheme() {
        "https" => Some(Security::Secure),
        "http" => Some(Security::NotSecure),
        _ => None,
    }
}

pub(super) fn connection_icon(url: &Url) -> Option<Icon> {
    security(url).map(security_icon)
}

fn security_icon(security: Security) -> Icon {
    match security {
        Security::Secure => Icon::Lock,
        Security::NotSecure => Icon::LockOpen,
    }
}

fn security_text(security: Security) -> (Text, Text) {
    match security {
        Security::Secure => (Text::ConnectionSecure, Text::ConnectionSecureHint),
        Security::NotSecure => (Text::NotSecure, Text::NotSecureHint),
    }
}

fn choice_id(kind: Kind, state: State) -> ElementId {
    SharedString::from(format!("site-{}-{}", kind.name(), state.name())).into()
}

impl Info {
    pub fn back(&mut self) -> bool {
        mem::replace(&mut self.stage, Stage::Overview) == Stage::ConfirmClear
    }
}

impl Anchor {
    fn track(&self, button: Stateful<Div>) -> Div {
        let bounds = Rc::clone(&self.0);
        div()
            .flex_none()
            .on_children_prepainted(move |children, _, _| {
                if let Some(button) = children.first() {
                    bounds.set(*button);
                }
            })
            .child(button)
    }

    fn below(&self) -> Point<Pixels> {
        self.0.get().bottom_left() + point(px(0.0), px(SPACING_PX))
    }
}

impl Browser {
    pub(super) fn site_badge(
        &self,
        url: Option<&Url>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let url = url?;
        if Page::of(url).is_some() {
            return Some(brand_badge(self.colors()).into_any_element());
        }
        let button = self.security_button(security(url)?, cx);
        Some(self.site_anchor.track(button).into_any_element())
    }

    fn security_button(&self, security: Security, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let hover = colors.raised_hover;
        let glyph = security_icon(security)
            .tinted(rgba(colors.muted))
            .size(px(ICON_PX));
        let button = match security {
            Security::Secure => div()
                .size(px(LOCK_PX))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(CONTROL_CORNER_PX))
                .child(glyph),
            Security::NotSecure => pill(colors).child(glyph).child(self.text(Text::NotSecure)),
        };
        button
            .id("site-info")
            .cursor_pointer()
            .hover(move |button| button.bg(rgba(hover)))
            .on_click(cx.listener(|browser, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                browser.show_site_info(cx);
            }))
    }

    fn show_site_info(&mut self, cx: &mut Context<Self>) {
        self.popover = Some(Popover::SiteInfo(Info {
            position: self.site_anchor.below(),
            stage: Stage::Overview,
        }));
        cx.notify();
    }

    fn security_row(&self, security: Security) -> Div {
        let colors = self.colors();
        let (title, hint) = security_text(security);
        div()
            .px_2()
            .py_1()
            .flex()
            .items_start()
            .gap_2()
            .child(security_icon(security).tinted(rgba(colors.muted)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.text(title)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgba(colors.muted))
                            .child(self.text(hint)),
                    ),
            )
    }

    fn state_choice(
        &self,
        setting: &Setting,
        state: State,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = self.colors();
        let hover = colors.overlay;
        let origin = setting.origin.clone();
        let kind = setting.kind;
        let choice = div()
            .id(choice_id(kind, state))
            .h(px(CHOICE_HEIGHT_PX))
            .px_2()
            .flex()
            .items_center()
            .rounded(px(CHOICE_CORNER_PX))
            .text_xs()
            .cursor_pointer()
            .on_click(cx.listener(move |browser, _: &ClickEvent, _, cx| {
                browser.set_permission(&origin, kind, state, cx)
            }))
            .child(self.text(state.label()));
        match state == setting.state {
            true => choice
                .bg(rgba(colors.surface))
                .shadow_sm()
                .font_weight(FontWeight::SEMIBOLD),
            false => choice
                .text_color(rgba(colors.muted))
                .hover(move |choice| choice.bg(rgba(hover))),
        }
    }

    fn permission_row(&self, setting: &Setting, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let choices = State::ALL.map(|state| self.state_choice(setting, state, cx));
        line(icon(setting.kind), self.text(setting.kind.label()), colors).child(
            div()
                .flex()
                .flex_none()
                .p(px(CHOICES_PADDING_PX))
                .gap(px(CHOICES_PADDING_PX))
                .rounded(px(CONTROL_CORNER_PX))
                .bg(rgba(colors.raised))
                .children(choices),
        )
    }

    fn permission_settings(&self, origin: &Origin, asked: &BTreeSet<Kind>) -> Vec<Setting> {
        let rules = self.runtime.permissions().rules(origin);
        let kinds: BTreeSet<Kind> = rules.keys().chain(asked).copied().collect();
        kinds
            .into_iter()
            .map(|kind| Setting {
                origin: origin.clone(),
                kind,
                state: rules
                    .get(&kind)
                    .copied()
                    .unwrap_or_else(|| kind.default_state()),
            })
            .collect()
    }

    fn clear_site_data(
        &mut self,
        view: &Entity<WebView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_popover(window, cx);
        let Some(cleared) = view.read(cx).clear_site_data() else {
            return;
        };
        let view = view.downgrade();
        cx.spawn(async move |_, cx| match cleared.await {
            Ok(()) => view.update(cx, WebView::reload).unwrap_or_default(),
            Err(error) => eprintln!("magpie: could not clear the site data: {error}"),
        })
        .detach();
    }

    fn ask_to_clear(&mut self, cx: &mut Context<Self>) {
        if let Some(Popover::SiteInfo(info)) = &mut self.popover {
            info.stage = Stage::ConfirmClear;
            cx.notify();
        }
    }

    fn clear_site_data_row(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let hover = colors.overlay;
        line(Icon::Trash, self.text(Text::ClearSiteData), colors)
            .id("site-clear-data")
            .cursor_pointer()
            .hover(move |row| row.bg(rgba(hover)))
            .on_click(cx.listener(|browser, _: &ClickEvent, _, cx| browser.ask_to_clear(cx)))
    }

    fn clear_confirmation(
        &self,
        view: &Entity<WebView>,
        host: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = self.colors();
        let view = view.clone();
        let cancel = text_button("site-clear-cancel", self.text(Text::Cancel), colors).on_click(
            cx.listener(|browser, _: &ClickEvent, window, cx| browser.step_back(window, cx)),
        );
        let clear = text_button("site-clear-confirm", self.text(Text::Clear), colors).on_click(
            cx.listener(move |browser, _: &ClickEvent, window, cx| {
                browser.clear_site_data(&view, window, cx)
            }),
        );
        div()
            .px_2()
            .py_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.locale().fill(Text::ClearSiteDataPrompt, host))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(cancel)
                    .child(clear),
            )
    }

    fn clearing(
        &self,
        stage: Stage,
        view: &Entity<WebView>,
        host: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match stage {
            Stage::Overview => self.clear_site_data_row(cx).into_any_element(),
            Stage::ConfirmClear => self.clear_confirmation(view, host, cx).into_any_element(),
        }
    }

    fn shield_row(&self, url: &Url, blocked: usize, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let shield = self.runtime.shield();
        let report = shield.breakdown(url);
        let mut header = div()
            .flex()
            .items_center()
            .gap_2()
            .child(Icon::Shield.tinted(rgba(colors.muted)))
            .child(
                div()
                    .flex_1()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Magpie Shield"),
            );
        let mut body = div().flex().flex_col().px_2().py_1().gap_1().text_xs();
        if shield.paused_on(url) {
            let target = url.clone();
            return body
                .child(
                    header.child(text_button("resume-site", "Resume", colors).on_click(
                        cx.listener(move |browser, _, _, cx| browser.toggle_shield(&target, cx)),
                    )),
                )
                .child("Paused for this domain");
        }
        let current = shield.protection(url);
        let target = url.clone();
        if shield.has_override(url) {
            header = header.child(text_button("reset-shield", "Use default", colors).on_click(
                cx.listener(move |browser, _, _, cx| browser.set_site_shield(&target, None, cx)),
            ));
        }
        let mut choices = div()
            .flex()
            .justify_between()
            .rounded_md()
            .bg(rgba(colors.overlay));
        for (index, &level) in Preset::ALL.iter().enumerate() {
            let target = url.clone();
            let hover = colors.row_hover;
            choices = choices.child(
                div()
                    .id(("shield", index))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when(level.protection() == current, |button| {
                        button.bg(rgba(colors.surface)).shadow_sm()
                    })
                    .hover(move |button| button.bg(rgba(hover)))
                    .child(level.label().into_owned())
                    .on_click(cx.listener(move |browser, _, _, cx| {
                        browser.set_site_shield(&target, Some(level), cx)
                    })),
            );
        }
        body = body.child(header).child(choices);
        if current.cookie_banners {
            body = body.child("Hides banners without choosing consent");
        }
        body.child(format!(
            "{blocked} blocked here · {} for this origin this session",
            report.total
        ))
        .when(report.total > 0, |row| {
            row.child(
                div()
                    .text_color(rgba(colors.muted))
                    .child(shield::breakdown(&report.by_category)),
            )
        })
    }

    pub(super) fn apply_selectors(&self, view: &Entity<WebView>, start: bool, cx: &Context<Self>) {
        let page = view.read(cx);
        let Some(origin) = page.origin() else {
            return;
        };
        let rules = self.store.selectors(page.profile(), &origin);
        page.send_selectors(&origin, &rules, start);
    }

    pub(super) fn start_zapper(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = self.active_view() {
            self.apply_selectors(view, true, cx);
        }
    }

    pub(super) fn edit_selectors(
        &self,
        view: &Entity<WebView>,
        origin: &Origin,
        edit: crate::storage::zapper::Edit,
        cx: &mut Context<Self>,
    ) {
        let page = view.read(cx);
        if self.active_view() != Some(view) || page.origin().as_ref() != Some(origin) {
            return;
        }
        let profile = page.profile().clone();
        if !self.store.change_selectors(&profile, origin, edit) {
            return;
        }
        let origin = origin.clone();
        super::window::each_browser(cx, move |browser, cx| {
            for pane in browser
                .live
                .values()
                .flatten()
                .chain(browser.preview.iter())
            {
                let page = pane.view.read(cx);
                if page.profile() == &profile && page.origin().as_ref() == Some(&origin) {
                    browser.apply_selectors(&pane.view, false, cx);
                }
            }
            cx.notify();
        });
    }

    fn zapper_controls(
        &self,
        view: &Entity<WebView>,
        origin: &Origin,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = self.colors();
        let count = self.store.selectors(view.read(cx).profile(), origin).len();
        let view = view.clone();
        let origin = origin.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_1()
            .child(
                text_button("zap", "Element Zapper", colors).on_click(cx.listener(
                    |browser, _, window, cx| {
                        browser.dismiss_popover(window, cx);
                        browser.start_zapper(cx);
                    },
                )),
            )
            .when(count > 0, |row| {
                row.child(
                    text_button("zap-reset", "Reset", colors).on_click(cx.listener(
                        move |browser, _, _, cx| {
                            browser.edit_selectors(
                                &view,
                                &origin,
                                crate::storage::zapper::Edit::Reset,
                                cx,
                            )
                        },
                    )),
                )
            })
    }

    pub(super) fn site_info(
        &self,
        info: &Info,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let view = self.active_view()?.clone();
        let (url, security, origin, asked, blocked) = {
            let page = view.read(cx);
            let url = page.url()?.clone();
            (
                url.clone(),
                security(&url)?,
                page.origin()?,
                page.asked().clone(),
                page.blocked_count(),
            )
        };
        let colors = self.colors();
        let rows: Vec<Div> = self
            .permission_settings(&origin, &asked)
            .iter()
            .map(|setting| self.permission_row(setting, cx))
            .collect();
        let card = panel(colors)
            .w(px(WIDTH_PX))
            .child(
                div()
                    .px_2()
                    .pt_1()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(origin.host().to_owned()),
            )
            .child(self.security_row(security))
            .child(self.zapper_controls(&view, &origin, cx))
            .child(divider(colors))
            .child(self.shield_row(&url, blocked, cx))
            .when(!rows.is_empty(), |card| {
                card.child(divider(colors))
                    .child(heading(self.text(Text::Permissions), colors))
                    .children(rows)
            })
            .child(divider(colors))
            .child(self.clearing(info.stage, &view, origin.host(), cx));
        Some(
            anchored()
                .position(info.position)
                .snap_to_window_with_margin(px(WINDOW_MARGIN_PX))
                .child(self.cutouts.see_through(PANEL_CORNER_PX).child(card)),
        )
    }
}
