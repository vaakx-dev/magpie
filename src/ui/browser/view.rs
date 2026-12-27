use super::*;
use crate::{
    config::desktop::Chrome,
    ui::{frame, session::host, surface},
};

const PEEK_ZONE_PX: f32 = 10.0;
const COMMAND_BAR_TOP_PX: f32 = 96.0;
const POPOVER_SPACING_PX: f32 = 8.0;
const POPOVER_OFFSET_PX: f32 = TOP_BAR_HEIGHT_PX + POPOVER_SPACING_PX;

impl Browser {
    fn pane_bar(&self, index: usize, url: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let expanded = self.hovered_pane == Some(index);
        let bar = div()
            .id(("pane-bar", index))
            .flex()
            .items_center()
            .gap_1()
            .h(px(if expanded { 30.0 } else { 5.0 }))
            .bg(rgba(colors.surface))
            .overflow_hidden()
            .on_hover(cx.listener(move |browser, hovered: &bool, _, cx| {
                if *hovered {
                    browser.hovered_pane = Some(index);
                } else if browser.hovered_pane == Some(index) {
                    browser.hovered_pane = None;
                }
                cx.notify();
            }));
        let bar =
            bar.when(expanded, |bar| {
                let action = |label: &'static str| {
                    div()
                        .id(label)
                        .text_xs()
                        .px_1()
                        .py_1()
                        .rounded_sm()
                        .hover(move |button| button.bg(rgba(colors.overlay)))
                        .child(label)
                };
                bar.px_2()
                    .text_xs()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(rgba(colors.muted))
                            .child(host(url).unwrap_or_else(|| "Magpie".to_owned())),
                    )
                    .child(
                        action("Swap Panes")
                            .on_click(cx.listener(|browser, _, _, cx| browser.swap_panes(cx))),
                    )
                    .child(action("Detach to Tab").on_click(
                        cx.listener(move |browser, _, _, cx| browser.detach_pane(index, cx)),
                    ))
                    .child(action("Close Pane").on_click(
                        cx.listener(move |browser, _, _, cx| browser.close_pane(index, cx)),
                    ))
            });
        self.cutouts
            .see_through(0.0)
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .child(bar)
    }
}

impl Browser {
    fn frame_inset(&self) -> f32 {
        if self.layout().chrome() == Chrome::Zen {
            0.0
        } else {
            self.desktop().inset() as f32
        }
    }

    fn page_radius(&self) -> f32 {
        if self.layout().chrome() == Chrome::Zen {
            0.0
        } else {
            self.desktop().radius() as f32
        }
    }

    fn panes(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = self.colors();
        if let Some(card) = self.preview_card(cx) {
            return vec![card.into_any_element()];
        }
        let mut banners = self.banners(cx);
        let Some((tab, panes)) = self
            .store
            .session
            .active_tab()
            .and_then(|tab| Some((tab, self.live.get(&tab.id)?)))
        else {
            let welcome = welcome(colors, self.text(Text::WelcomeHint), self.page_radius())
                .relative()
                .child(self.top_overlays(banners, None, cx));
            return vec![welcome.into_any_element()];
        };
        let split = panes.len() > 1;
        let ring_color = colors.muted;
        let fullscreen = self.fullscreen.active();
        let corner_px = match fullscreen {
            true => 0.0,
            false => self.page_radius(),
        };
        let visible: Vec<(usize, &Pane)> = panes
            .iter()
            .enumerate()
            .filter(|(_, pane)| self.fullscreen.shows(pane.view.entity_id()))
            .collect();
        let two_up = visible.len() == 2 && !fullscreen;
        let ratio = self.split_divider.ratio;
        let mut elements = Vec::with_capacity(visible.len() + usize::from(two_up));
        for (slot, (index, pane)) in visible.into_iter().enumerate() {
            if two_up && slot == 1 {
                elements.push(self.split_divider_handle(cx).into_any_element());
            }
            let ring: Hsla = match index == tab.focused_index() {
                true => rgba(ring_color).into(),
                false => transparent_black(),
            };
            let box_el = div()
                .relative()
                .h_full()
                .min_w_0()
                .overflow_hidden()
                .bg(rgba(colors.surface))
                .rounded(px(corner_px))
                .when(!fullscreen, |pane| pane.shadow_sm())
                .when(split && !fullscreen, |pane| {
                    pane.border_1().border_color(ring)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |browser, _, _, cx| browser.focus_pane(index, cx)),
                )
                .child(webview::surface(
                    pane.view.clone(),
                    self.cutouts.clone(),
                    corner_px,
                ))
                .when(two_up, |pane| {
                    let url = tab.pane(index).map_or("", |pane| pane.url.as_str());
                    pane.child(self.pane_bar(index, url, cx))
                })
                .child(self.top_overlays(banners.take(), Some(&pane.view), cx))
                .children(self.login_dropdown(&pane.view, cx));
            let sized = match (two_up, slot) {
                (true, 0) => box_el.flex_none().w(relative(ratio)),
                _ => box_el.flex_1(),
            };
            elements.push(sized.into_any_element());
        }
        elements
    }

    fn sliding_row_width_px(&self, window: &Window) -> Option<f32> {
        let sliding = self.slide.moving() && !self.fullscreen.active();
        let window_width_px = f32::from(window.viewport_size().width);
        sliding.then_some(window_width_px - 2.0 * self.frame_inset())
    }

    fn pane_row(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let row_bounds = Rc::clone(&self.split_divider.row_bounds);
        let measure = canvas(
            move |bounds, _, _| row_bounds.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let split_gap = match self.split_active() && !self.fullscreen.active() {
            true => 0.0,
            false => INSET_PX,
        };
        let row = div()
            .relative()
            .h_full()
            .flex()
            .flex_row()
            .gap(px(split_gap))
            .child(measure)
            .children(self.panes(cx));
        let row = match self.sliding_row_width_px(window) {
            Some(width_px) => row.flex_none().w(px(width_px)),
            None => row.flex_1().min_w_0(),
        };
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .when(self.layout().sidebar_side == Side::Left, |anchor| {
                anchor.justify_end()
            })
            .child(row)
            .on_drag_move(cx.listener(Self::track_split_drag))
            .children(self.split_zones(cx))
            .children(self.bottom_overlays(cx).into_iter().flatten())
    }

    fn viewport(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = self.layout();
        let docked = self.docked_width_px().is_some();
        let side = layout.sidebar_side;
        div()
            .track_focus(&self.focus)
            .flex_1()
            .h_full()
            .min_w_0()
            .p(px(self.frame_inset()))
            .when(docked && side == Side::Left, |viewport| viewport.pl_0())
            .when(docked && side == Side::Right, |viewport| viewport.pr_0())
            .when(layout.top_bar.on(), |viewport| viewport.pt_0())
            .when(self.fullscreen.active(), |viewport| viewport.p_0())
            .when(self.slide.moving(), |viewport| viewport.overflow_hidden())
            .flex()
            .flex_col()
            .child(self.pane_row(window, cx))
    }

    fn docked_width_px(&self) -> Option<f32> {
        let openness = self.slide.openness();
        if self.fullscreen.active() || openness == 0.0 {
            return None;
        }
        let inset = self.frame_inset();
        Some(inset + (self.sidebar_width_px() - inset) * openness)
    }

    fn docked_sidebar(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let width_px = self.docked_width_px()?;
        let settled = !self.slide.moving();
        let dock = div()
            .relative()
            .w(px(width_px))
            .h_full()
            .flex_none()
            .flex()
            .overflow_hidden()
            .when(self.layout().sidebar_side == Side::Left, |dock| {
                dock.justify_end()
            })
            .child(self.sidebar(window, cx))
            .when(settled, |dock| dock.child(self.resize_handle(cx)));
        Some(dock.into_any_element())
    }

    fn drop_stale_hover(&mut self, window: &Window) {
        if window.is_window_hovered() {
            return;
        }
        self.hovered_pane = None;
        self.peek = Peek::default();
        self.resize.leave();
        self.tiles.leave();
    }

    fn follow_sidebar(&mut self, window: &Window) {
        self.slide.follow(self.layout().sidebar);
        if self.slide.moving() {
            window.request_animation_frame();
        }
    }

    fn body(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_row()
            .when(self.layout().sidebar_side == Side::Right, |body| {
                body.flex_row_reverse()
            })
            .children(self.docked_sidebar(window, cx))
            .child(self.viewport(window, cx))
    }

    pub(in crate::ui) fn on_sidebar_side<E: Styled>(&self, element: E, inset_px: f32) -> E {
        match self.layout().sidebar_side {
            Side::Left => element.left(px(inset_px)),
            Side::Right => element.right(px(inset_px)),
        }
    }

    fn below_top_bar(&self, element: Div) -> Div {
        let top = match self.layout().top_bar {
            Switch::Off => 0.0,
            Switch::On => TOP_BAR_HEIGHT_PX,
        };
        self.on_sidebar_side(element.absolute().top(px(top)).bottom_0(), 0.0)
    }

    fn edge_reveal(&self, window: &Window, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if self.layout().sidebar != Sidebar::Hidden {
            return None;
        }
        let revealed = self.reveal == Some(Reveal::Sidebar);
        let base = match revealed {
            true => self.cutouts.see_through(0.0),
            false => div(),
        };
        let edge = self
            .below_top_bar(base)
            .id("sidebar-edge")
            .on_hover(cx.listener(|browser, hovered: &bool, _, cx| {
                browser.reveal(Reveal::Sidebar, *hovered, cx)
            }));
        Some(match revealed {
            true => edge
                .bg(frame::background(
                    self.colors().frame,
                    self.colors().frame_end,
                ))
                .shadow_2xl()
                .occlude()
                .child(self.sidebar(window, cx)),
            false => edge.w(px(PEEK_ZONE_PX)),
        })
    }

    fn pill_reveal(&self, window: &Window, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let layout = self.layout();
        let bare = layout.sidebar == Sidebar::Hidden && !layout.top_bar.on();
        bare.then(|| self.pill_corner(window, cx))
    }

    fn popover_anchor(&self) -> Div {
        let anchor = self
            .cutouts
            .see_through(PANEL_CORNER_PX)
            .absolute()
            .bottom(px(INSET_PX))
            .flex()
            .flex_col();
        let layout = self.layout();
        match (layout.top_bar, layout.sidebar, self.density()) {
            (Switch::On, _, _) => anchor.top(px(TOP_BAR_HEIGHT_PX)).right(px(INSET_PX)),
            (Switch::Off, Sidebar::Shown, Density::Compact) => {
                self.on_sidebar_side(anchor.top(px(INSET_PX)), self.sidebar_width_px())
            }
            (Switch::Off, Sidebar::Shown, Density::Roomy) => {
                let top_px = self.chrome_height_px() + POPOVER_SPACING_PX;
                self.on_sidebar_side(anchor.top(px(top_px)), INSET_PX)
            }
            (Switch::Off, _, _) => {
                self.on_sidebar_side(anchor.top(px(POPOVER_OFFSET_PX)), INSET_PX)
            }
        }
    }

    fn popover_overlay(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let overlay = div().absolute().inset_0().occlude().on_mouse_down(
            MouseButton::Left,
            cx.listener(|browser, _, window, cx| browser.dismiss_popover(window, cx)),
        );
        Some(match self.popover.as_ref()? {
            Popover::Library(drawer) => overlay.child(self.library_panel(drawer, cx)),
            Popover::Studio(studio) => {
                overlay.child(self.popover_anchor().child(self.studio(studio, cx)))
            }
            Popover::Menu(layers) => {
                overlay.child(self.popover_anchor().child(self.menu(layers, cx)))
            }
            Popover::Passwords(passwords) => {
                overlay.child(self.popover_anchor().child(passwords.sheet.clone()))
            }
            Popover::Context(menu) => overlay
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|browser, _, window, cx| browser.dismiss_popover(window, cx)),
                )
                .when(menu.is_dragging_volume(), |overlay| {
                    overlay
                        .on_mouse_move(cx.listener(Self::drag_context_volume))
                        .on_mouse_up(MouseButton::Left, cx.listener(Self::release_context_volume))
                        .on_mouse_up_out(
                            MouseButton::Left,
                            cx.listener(Self::release_context_volume),
                        )
                })
                .children(self.context_menu(menu, cx)),
            Popover::SiteInfo(info) => overlay.children(self.site_info(info, cx)),
        })
    }

    fn palette_overlay(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let palette = self.palette.as_ref()?;
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .justify_center()
                .items_start()
                .pt(px(COMMAND_BAR_TOP_PX))
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|browser, _, window, cx| browser.hide_palette(window, cx)),
                )
                .child(
                    self.cutouts
                        .see_through(PANEL_CORNER_PX)
                        .child(palette.bar.clone()),
                ),
        )
    }
}

fn welcome(colors: &Colors, hint: &'static str, radius: f32) -> Div {
    div()
        .flex_1()
        .h_full()
        .rounded(px(radius))
        .bg(rgba(colors.surface))
        .shadow_sm()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .child(
            div()
                .text_3xl()
                .font_weight(gpui::FontWeight::BOLD)
                .child("Magpie"),
        )
        .child(div().text_color(rgba(colors.muted)).child(hint))
}

impl Focusable for Browser {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Browser {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.chrome = surface::space_colors(self.scheme(), self.current().color_theme);
        let title = self
            .active_view()
            .map(|view| format!("{} — Magpie", view.read(cx).title()))
            .unwrap_or_else(|| "Magpie".to_owned());
        window.set_window_title(&title);
        self.drop_stale_find(window, cx);
        self.cutouts.clear();
        if !cx.has_active_drag() {
            self.split_drop = false;
        }
        if self.current().active != self.presented_tab || !self.split_active() {
            self.hovered_pane = None;
        }
        self.sync_fullscreen(window, cx);
        self.follow_sidebar(window);
        self.drop_stale_hover(window);
        self.show_views(cx);
        self.follow_login_field(window, cx);
        self.route_escape(cx);
        let colors = self.colors();
        let chrome = !self.fullscreen.active();
        div()
            .key_context("Browser")
            .capture_any_mouse_down(cx.listener(Self::release_page_focus))
            .on_any_mouse_down(cx.listener(Self::focus_unclaimed))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::close_login_dropdown))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::click_away_from_toast))
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|browser, _, window, cx| browser.back(&Back, window, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|browser, _, window, cx| browser.forward(&Forward, window, cx)),
            )
            .on_action(cx.listener(Self::customize_action))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::new_tab))
            .on_action(cx.listener(Self::new_window))
            .on_action(cx.listener(Self::new_private_window))
            .on_action(cx.listener(Self::edit_address_action))
            .on_action(cx.listener(Self::back))
            .on_action(cx.listener(Self::forward))
            .on_action(cx.listener(Self::reload))
            .on_action(cx.listener(Self::hard_reload))
            .on_action(cx.listener(Self::print))
            .on_action(cx.listener(Self::save_page))
            .on_action(cx.listener(Self::open_dev_tools))
            .on_action(cx.listener(Self::close_tab))
            .on_action(cx.listener(Self::reopen_closed_tab))
            .on_action(cx.listener(Self::split_view))
            .on_action(cx.listener(Self::swap_panes_action))
            .on_action(cx.listener(Self::focus_next_pane_action))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(Self::dismiss_topmost))
            .on_action(cx.listener(Self::open_find))
            .on_action(cx.listener(Self::zoom_in))
            .on_action(cx.listener(Self::zoom_out))
            .on_action(cx.listener(Self::reset_zoom))
            .on_action(cx.listener(Self::show_downloads))
            .on_action(cx.listener(Self::show_history))
            .on_action(cx.listener(Self::show_bookmarks))
            .on_action(cx.listener(Self::view_source))
            .on_action(cx.listener(Self::copy_url))
            .on_action(cx.listener(Self::next_space_action))
            .on_action(cx.listener(Self::previous_space_action))
            .on_action(cx.listener(Self::toggle_mute_action))
            .on_action(cx.listener(Self::toggle_pin_tab_action))
            .on_action(cx.listener(Self::duplicate_tab_action))
            .on_action(cx.listener(Self::toggle_fullscreen))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::previous_tab))
            .on_action(cx.listener(Self::select_tab))
            .on_action(cx.listener(Self::toggle_favorite_action))
            .on_action(cx.listener(Self::toggle_reader))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(frame::background(colors.frame, colors.frame_end))
            .font_family("Segoe UI")
            .text_sm()
            .text_color(rgba(colors.text))
            .when(chrome && self.layout().top_bar.on(), |root| {
                root.child(self.top_bar(window, cx))
            })
            .when(chrome && self.layout().chrome() == Chrome::Top, |root| {
                root.child(self.top_tabs(cx))
            })
            .child(self.body(window, cx))
            .when(chrome, |root| {
                root.children(self.edge_reveal(window, cx))
                    .children(self.pill_reveal(window, cx))
            })
            .children(self.address_suggestions_overlay(cx))
            .children(self.popover_overlay(cx))
            .children(self.palette_overlay(cx))
            .children(self.resize_overlay(cx))
            .children(self.onboarding_overlay(cx))
    }
}
