use gpui::{
    App, Div, ElementId, Entity, Focusable, FontWeight, IntoElement, MouseButton, SharedString,
    Stateful, div, prelude::*, px, rgba,
};

use super::keyring::Problem;
use crate::{
    locale::{Locale, Text},
    ui::{
        field::Field,
        icon::Icon,
        surface::{CONTROL_CORNER_PX, Colors, INNER_CORNER_PX, PANEL_CORNER_PX, surface, tint},
    },
};
use magpie_engine::bitwarden::Code;

#[derive(Clone, Copy)]
pub struct Look {
    pub colors: &'static Colors,
    pub locale: Locale,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Emphasis {
    Primary,
    Secondary,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    On,
    Off,
}

impl From<bool> for Selection {
    fn from(on: bool) -> Self {
        match on {
            true => Selection::On,
            false => Selection::Off,
        }
    }
}

const BUTTON_HEIGHT_PX: f32 = 30.0;
const INPUT_HEIGHT_PX: f32 = 32.0;
const ICON_BUTTON_PX: f32 = 30.0;
const AVATAR_PX: f32 = 32.0;
const ROW_INSET_PX: f32 = 4.0;
const PRIMARY_HOVER_OPACITY: f32 = 0.9;
const AVATAR_ALPHA: u8 = 0x12;
const PILL_HEIGHT_PX: f32 = 24.0;
const SEGMENT_HEIGHT_PX: f32 = 26.0;
const MONO_FONT: &str = "Cascadia Mono";
const CODE_GROUP: usize = 3;

pub fn grouped_code(digits: &str) -> String {
    match digits.len() > CODE_GROUP + 1 {
        true => format!("{} {}", &digits[..CODE_GROUP], &digits[CODE_GROUP..]),
        false => digits.to_owned(),
    }
}

impl Look {
    pub fn text(&self, text: Text) -> &'static str {
        self.locale.text(text)
    }

    pub fn fill(&self, text: Text, value: &str) -> String {
        self.locale.fill(text, value)
    }

    pub fn float(&self) -> Div {
        surface(self.colors)
            .rounded(px(PANEL_CORNER_PX))
            .py_1()
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }

    pub fn button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        emphasis: Emphasis,
    ) -> Stateful<Div> {
        let colors = self.colors;
        let hover = colors.raised_hover;
        let button = div()
            .id(id)
            .h(px(BUTTON_HEIGHT_PX))
            .px_3()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_1p5()
            .rounded(px(CONTROL_CORNER_PX))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .child(label.into());
        match emphasis {
            Emphasis::Primary => button
                .bg(rgba(colors.text))
                .text_color(rgba(colors.on_text))
                .hover(|button| button.opacity(PRIMARY_HOVER_OPACITY)),
            Emphasis::Secondary => button
                .bg(rgba(colors.raised))
                .hover(move |button| button.bg(rgba(hover))),
        }
    }

    pub fn icon_button(&self, id: impl Into<ElementId>, icon: impl IntoElement) -> Stateful<Div> {
        let hover = self.colors.overlay;
        div()
            .id(id)
            .size(px(ICON_BUTTON_PX))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(INNER_CORNER_PX))
            .cursor_pointer()
            .hover(move |button| button.bg(rgba(hover)))
            .child(icon)
    }

    pub fn toggle_button(
        &self,
        id: impl Into<ElementId>,
        icon: Icon,
        selection: Selection,
    ) -> Stateful<Div> {
        let colors = self.colors;
        let button = self.icon_button(id, icon.tinted(rgba(colors.muted)));
        match selection {
            Selection::On => button.bg(rgba(colors.raised)),
            Selection::Off => button,
        }
    }

    pub fn segments(&self) -> Div {
        div()
            .flex()
            .gap_0p5()
            .p_0p5()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(self.colors.raised))
    }

    pub fn segment(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selection: Selection,
    ) -> Stateful<Div> {
        let colors = self.colors;
        let segment = div()
            .id(id)
            .flex_1()
            .h(px(SEGMENT_HEIGHT_PX))
            .px_2()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(INNER_CORNER_PX))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .child(label.into());
        match selection {
            Selection::On => segment
                .bg(rgba(colors.surface))
                .text_color(rgba(colors.text)),
            Selection::Off => segment
                .text_color(rgba(colors.muted))
                .hover(move |segment| segment.text_color(rgba(colors.text))),
        }
    }

    pub fn chip(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        selection: Selection,
    ) -> Stateful<Div> {
        let colors = self.colors;
        let chip = div()
            .id(id)
            .h(px(SEGMENT_HEIGHT_PX))
            .px_2p5()
            .flex()
            .items_center()
            .rounded(px(CONTROL_CORNER_PX))
            .border_1()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .child(label.into());
        match selection {
            Selection::On => chip
                .bg(rgba(colors.text))
                .border_color(rgba(colors.text))
                .text_color(rgba(colors.on_text)),
            Selection::Off => chip
                .border_color(rgba(colors.line))
                .text_color(rgba(colors.muted)),
        }
    }

    pub fn code_pill(&self, id: impl Into<ElementId>, code: &Code) -> Stateful<Div> {
        let colors = self.colors;
        let hover = colors.raised_hover;
        div()
            .id(id)
            .h(px(PILL_HEIGHT_PX))
            .px_2()
            .flex()
            .flex_none()
            .items_center()
            .gap_1p5()
            .rounded(px(INNER_CORNER_PX))
            .bg(rgba(colors.raised))
            .cursor_pointer()
            .hover(move |pill| pill.bg(rgba(hover)))
            .child(self.mono(grouped_code(&code.digits)).text_xs())
            .child(
                div()
                    .text_xs()
                    .text_color(rgba(colors.muted))
                    .child(format!("{}s", code.remaining_secs)),
            )
    }

    pub fn fill_chip(&self, id: impl Into<ElementId>) -> Stateful<Div> {
        let colors = self.colors;
        div()
            .id(id)
            .h(px(PILL_HEIGHT_PX))
            .px_2p5()
            .flex()
            .flex_none()
            .items_center()
            .rounded(px(INNER_CORNER_PX))
            .bg(rgba(colors.text))
            .text_color(rgba(colors.on_text))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.text(Text::Fill))
    }

    pub fn mono(&self, text: impl Into<SharedString>) -> Div {
        div()
            .font_family(MONO_FONT)
            .font_weight(FontWeight::SEMIBOLD)
            .child(text.into())
    }

    pub fn menu(&self) -> Div {
        div()
            .mx_2()
            .my_0p5()
            .p_1()
            .flex()
            .flex_col()
            .rounded(px(CONTROL_CORNER_PX))
            .border_1()
            .border_color(rgba(self.colors.line))
    }

    pub fn menu_item(&self, id: impl Into<ElementId>, icon: Icon, label: Text) -> Stateful<Div> {
        let colors = self.colors;
        let hover = colors.overlay;
        div()
            .id(id)
            .h(px(BUTTON_HEIGHT_PX))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(CONTROL_CORNER_PX))
            .text_xs()
            .cursor_pointer()
            .hover(move |item| item.bg(rgba(hover)))
            .child(icon.tinted(rgba(colors.muted)))
            .child(self.text(label))
    }

    pub fn section(&self, label: impl Into<SharedString>, count: usize) -> Div {
        div()
            .px_3p5()
            .pt_2()
            .pb_1()
            .flex()
            .justify_between()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba(self.colors.muted))
            .child(label.into())
            .child(count.to_string())
    }

    pub fn label(&self, text: Text) -> Div {
        div()
            .text_xs()
            .text_color(rgba(self.colors.muted))
            .child(self.text(text))
    }

    pub fn secret_input(&self, field: &Entity<Field>, cx: &App) -> Div {
        let icon = match field.read(cx).revealed() {
            true => Icon::EyeOff,
            false => Icon::Eye,
        };
        let shown = field.clone();
        self.input(field, cx).pr_0p5().child(
            self.icon_button("reveal", icon.tinted(rgba(self.colors.muted)))
                .on_click(move |_, _, cx| shown.update(cx, Field::toggle_reveal)),
        )
    }

    pub fn link(&self, id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
        let text = self.colors.text;
        div()
            .id(id)
            .py_1()
            .flex()
            .items_center()
            .gap_1()
            .text_xs()
            .text_color(rgba(self.colors.muted))
            .cursor_pointer()
            .hover(move |link| link.text_color(rgba(text)))
            .child(label.into())
    }

    pub fn input_frame(&self) -> Div {
        div()
            .min_w_0()
            .h(px(INPUT_HEIGHT_PX))
            .px_3()
            .flex()
            .items_center()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(self.colors.raised))
    }

    pub fn input(&self, field: &Entity<Field>, cx: &App) -> Div {
        let focus = field.focus_handle(cx);
        self.input_frame()
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, _| focus.focus(window))
            .child(field.clone())
    }

    pub fn header(&self) -> Div {
        div().flex().items_center().gap_3().pl_3p5().pr_2().py_1p5()
    }

    pub fn row(&self, id: impl Into<ElementId>) -> Stateful<Div> {
        let hover = self.colors.overlay;
        div()
            .id(id)
            .mx(px(ROW_INSET_PX))
            .px_2p5()
            .py_2()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(CONTROL_CORNER_PX))
            .cursor_pointer()
            .hover(move |row| row.bg(rgba(hover)))
    }

    pub fn avatar(&self, content: impl IntoElement) -> Div {
        div()
            .size(px(AVATAR_PX))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(tint(self.colors.text, AVATAR_ALPHA))
            .font_weight(FontWeight::BOLD)
            .child(content)
    }

    pub fn initial(&self, text: &str) -> Div {
        let initial = text
            .chars()
            .find(|character| character.is_alphanumeric())
            .map(|character| character.to_uppercase().to_string())
            .unwrap_or_default();
        self.avatar(initial)
    }

    pub fn titled(&self, title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title.into()),
            )
            .child(
                div()
                    .truncate()
                    .text_xs()
                    .text_color(rgba(self.colors.muted))
                    .child(detail.into()),
            )
    }

    pub fn separator(&self) -> Div {
        div().h(px(1.0)).mx_1p5().my_1().bg(rgba(self.colors.line))
    }

    pub fn note(&self, text: impl Into<SharedString>) -> Div {
        div()
            .px_4()
            .py_2()
            .text_xs()
            .text_color(rgba(self.colors.muted))
            .child(text.into())
    }

    pub fn problem(&self, problem: Option<&Problem>) -> Option<Div> {
        let message = match problem? {
            Problem::Failed(message) => SharedString::from(message.clone()),
            Problem::WrongCode => self.text(Text::WrongCode).into(),
        };
        Some(
            div()
                .mx_2()
                .px_2()
                .py_1()
                .rounded(px(CONTROL_CORNER_PX))
                .text_xs()
                .bg(rgba(self.colors.raised))
                .child(message),
        )
    }
}
