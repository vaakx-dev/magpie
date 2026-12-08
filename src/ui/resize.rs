use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    Bounds, Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Task,
    Window, div, prelude::*, px,
};

use super::{browser::Browser, frame::INSET_PX, surface::tint};
use crate::config::{Side, SidebarWidth};

const LINE_PX: f32 = 2.0;
const HIT_PX: f32 = 4.0;
const SPLIT_HIT_PX: f32 = 6.0;
const SPLIT_MIN_RATIO: f32 = 0.2;
const SPLIT_MAX_RATIO: f32 = 0.8;
const SEAM_MARGIN_PX: f32 = (INSET_PX - HIT_PX) / 2.0;
const HOVER_ALPHA: u8 = 0x99;
const DRAG_ALPHA: u8 = 0xff;
const HOVER_DWELL: Duration = Duration::from_millis(180);

pub struct SplitDivider {
    pub ratio: f32,
    pub dragging: bool,
    pub row_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Default for SplitDivider {
    fn default() -> Self {
        Self {
            ratio: 0.5,
            dragging: false,
            row_bounds: Rc::new(Cell::new(None)),
        }
    }
}

#[derive(Clone, Copy)]
struct Grip {
    offset_px: f32,
    width: SidebarWidth,
}

#[derive(Default)]
enum Hover {
    #[default]
    Away,
    Dwelling {
        _timer: Task<()>,
    },
    Lit,
}

#[derive(Default)]
pub struct Handle {
    grip: Option<Grip>,
    hover: Hover,
}

impl Handle {
    pub fn leave(&mut self) {
        self.hover = Hover::Away;
    }

    fn line_alpha(&self) -> Option<u8> {
        match (self.grip, &self.hover) {
            (Some(_), _) => Some(DRAG_ALPHA),
            (None, Hover::Lit) => Some(HOVER_ALPHA),
            (None, _) => None,
        }
    }
}

impl Browser {
    pub(super) fn sidebar_width_px(&self) -> f32 {
        self.resize
            .grip
            .map_or(self.layout().sidebar_width, |grip| grip.width)
            .px()
    }

    fn reach_px(&self, x: Pixels, window: &Window) -> f32 {
        let x = f32::from(x);
        match self.layout().sidebar_side {
            Side::Left => x,
            Side::Right => f32::from(window.viewport_size().width) - x,
        }
    }

    fn grab(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let width_px = self.sidebar_width_px();
        self.resize.grip = Some(Grip {
            offset_px: width_px - self.reach_px(event.position.x, window),
            width: SidebarWidth::new(width_px),
        });
        cx.notify();
    }

    fn drag(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(grip) = self.resize.grip {
            let proposed_px = self.reach_px(event.position.x, window) + grip.offset_px;
            let width = SidebarWidth::new(proposed_px);
            self.resize.grip = Some(Grip { width, ..grip });
            cx.notify();
        }
    }

    fn release(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(grip) = self.resize.grip.take() {
            self.change_settings(|settings| settings.layout.sidebar_width = grip.width, cx);
        }
    }

    fn light_after_dwell(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |browser, cx| {
            cx.background_executor().timer(HOVER_DWELL).await;
            browser
                .update(cx, |browser, cx| {
                    browser.resize.hover = Hover::Lit;
                    cx.notify();
                })
                .ok();
        })
    }

    fn approach_handle(&mut self, _: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.resize.hover, Hover::Away) {
            self.resize.hover = Hover::Dwelling {
                _timer: Self::light_after_dwell(cx),
            };
        }
    }

    fn leave_handle(&mut self, hovered: &bool, _: &mut Window, cx: &mut Context<Self>) {
        if !hovered {
            self.resize.leave();
            cx.notify();
        }
    }

    pub(super) fn resize_handle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = self.colors().text;
        let line = div()
            .w(px(LINE_PX))
            .h_full()
            .rounded_full()
            .when_some(self.resize.line_alpha(), |line, alpha| {
                line.bg(tint(ink, alpha))
            });
        let handle = div()
            .id("sidebar-resize")
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(HIT_PX))
            .when(!self.layout().top_bar.on(), |handle| {
                handle.pt(px(INSET_PX))
            })
            .pb(px(INSET_PX))
            .flex()
            .justify_center()
            .cursor_col_resize()
            .on_mouse_move(cx.listener(Self::approach_handle))
            .on_hover(cx.listener(Self::leave_handle))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::grab))
            .child(line);
        match self.layout().sidebar_side {
            Side::Left => handle.right(px(SEAM_MARGIN_PX)),
            Side::Right => handle.left(px(SEAM_MARGIN_PX)),
        }
    }

    pub(super) fn split_divider_handle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = self.colors().text;
        let dragging = self.split_divider.dragging;
        div()
            .id("split-divider")
            .flex_none()
            .w(px(SPLIT_HIT_PX))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_col_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|browser, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if event.click_count >= 2 {
                        browser.split_divider.ratio = 0.5;
                        browser.split_divider.dragging = false;
                    } else {
                        browser.split_divider.dragging = true;
                    }
                    cx.notify();
                }),
            )
            .child(
                div()
                    .w(px(LINE_PX))
                    .h(px(36.0))
                    .rounded_full()
                    .bg(tint(ink, if dragging { DRAG_ALPHA } else { 0x44 }))
                    .hover(move |line| line.bg(tint(ink, HOVER_ALPHA))),
            )
    }

    fn drag_split(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !self.split_divider.dragging {
            return;
        }
        let Some(bounds) = self.split_divider.row_bounds.get() else {
            return;
        };
        let width = f32::from(bounds.size.width);
        if width <= 1.0 {
            return;
        }
        let ratio = ((f32::from(event.position.x) - f32::from(bounds.origin.x)) / width)
            .clamp(SPLIT_MIN_RATIO, SPLIT_MAX_RATIO);
        self.split_divider.ratio = ratio;
        cx.notify();
    }

    fn release_split(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.split_divider.dragging {
            self.split_divider.dragging = false;
            cx.notify();
        }
    }

    pub(super) fn resize_overlay(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if self.split_divider.dragging {
            return Some(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .cursor_col_resize()
                    .on_mouse_move(cx.listener(Self::drag_split))
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::release_split))
                    .on_mouse_up_out(MouseButton::Left, cx.listener(Self::release_split)),
            );
        }
        self.resize.grip.is_some().then(|| {
            div()
                .absolute()
                .inset_0()
                .occlude()
                .cursor_col_resize()
                .on_mouse_move(cx.listener(Self::drag))
                .on_mouse_up(MouseButton::Left, cx.listener(Self::release))
                .on_mouse_up_out(MouseButton::Left, cx.listener(Self::release))
        })
    }
}
