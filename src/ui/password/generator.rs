use gpui::{App, Context, Div, EventEmitter, Global, Window, div, prelude::*, px, rgba};
use zeroize::Zeroizing;

use super::{
    copy::put,
    look::{Emphasis, Look, Selection},
    outcome::Event,
};
use crate::{
    internal::settings::Part,
    locale::Text,
    ui::{icon::Icon, surface::CONTROL_CORNER_PX},
};
use magpie_engine::bitwarden::password::{Class, Mode, Recipe};

#[derive(Default)]
struct Chosen(Recipe);

impl Global for Chosen {}

pub struct Generator {
    look: Look,
    action: Text,
    preview: Zeroizing<String>,
}

const CLASS_LABELS: [(Class, &str); 4] = [
    (Class::Uppercase, "A-Z"),
    (Class::Lowercase, "a-z"),
    (Class::Numbers, "0-9"),
    (Class::Symbols, "!@#$"),
];

fn recipe(cx: &App) -> Recipe {
    cx.try_global::<Chosen>()
        .map(|chosen| chosen.0.clone())
        .unwrap_or_default()
}

pub fn generate(cx: &App) -> Option<Zeroizing<String>> {
    recipe(cx).generate().ok()
}

impl EventEmitter<Event> for Generator {}

impl Generator {
    pub fn new(look: Look, action: Text, cx: &mut Context<Self>) -> Self {
        Self {
            look,
            action,
            preview: generate(cx).unwrap_or_default(),
        }
    }

    fn regenerate(&mut self, cx: &mut Context<Self>) {
        self.preview = generate(cx).unwrap_or_default();
        cx.notify();
    }

    fn adjust(&mut self, change: impl FnOnce(&mut Recipe), cx: &mut Context<Self>) {
        change(&mut cx.default_global::<Chosen>().0);
        self.regenerate(cx);
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let notice = put(self.preview.clone(), Part::Password, cx);
        cx.emit(Event::Said(notice));
    }

    fn mode(&self, recipe: &Recipe, cx: &Context<Self>) -> Div {
        let look = self.look;
        let segment = |mode: Mode, label: Text| {
            look.segment(
                ("mode", label as usize),
                look.text(label),
                Selection::from(recipe.mode == mode),
            )
            .on_click(cx.listener(move |generator, _, _, cx| {
                generator.adjust(|recipe| recipe.mode = mode, cx)
            }))
        };
        look.segments()
            .child(segment(Mode::Password, Text::Password))
            .child(segment(Mode::Passphrase, Text::Passphrase))
    }

    fn preview(&self, cx: &Context<Self>) -> Div {
        let look = self.look;
        div()
            .p_2()
            .pl_3()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(look.colors.raised))
            .child(
                look.mono(self.preview.to_string())
                    .flex_1()
                    .min_w_0()
                    .text_sm(),
            )
            .child(
                look.icon_button("regenerate", Icon::RotateCw.tinted(rgba(look.colors.muted)))
                    .on_click(cx.listener(|generator, _, _, cx| generator.regenerate(cx))),
            )
    }

    fn stepper(
        &self,
        label: Text,
        value: usize,
        change: fn(&mut Recipe, usize),
        cx: &Context<Self>,
    ) -> Div {
        let look = self.look;
        let muted = rgba(look.colors.muted);
        let step = move |id: &'static str, icon: Icon, next: usize| {
            look.icon_button(id, icon.tinted(muted))
                .on_click(cx.listener(move |generator, _, _, cx| {
                    generator.adjust(|recipe| change(recipe, next), cx)
                }))
        };
        div()
            .flex()
            .items_center()
            .gap_1()
            .text_xs()
            .child(div().flex_1().child(look.text(label)))
            .child(step("fewer", Icon::Minus, value.saturating_sub(1)))
            .child(look.mono(value.to_string()).text_xs())
            .child(step("more", Icon::Plus, value + 1))
    }

    fn classes(&self, recipe: &Recipe, shown: &[Class], cx: &Context<Self>) -> Div {
        let look = self.look;
        let chips = CLASS_LABELS
            .into_iter()
            .filter(|(class, _)| shown.contains(class))
            .map(|(class, label)| {
                look.chip(
                    ("class", class as usize),
                    label,
                    Selection::from(recipe.includes(class)),
                )
                .on_click(cx.listener(move |generator, _, _, cx| {
                    generator.adjust(|recipe| recipe.toggle(class), cx)
                }))
            });
        div().flex().flex_wrap().gap_1p5().children(chips)
    }

    fn options(&self, recipe: &Recipe, cx: &Context<Self>) -> Div {
        let options = div().flex().flex_col().gap_2();
        match recipe.mode {
            Mode::Password => options
                .child(self.stepper(Text::Length, recipe.length(), Recipe::set_length, cx))
                .child(self.classes(recipe, &Class::ALL, cx)),
            Mode::Passphrase => options
                .child(self.stepper(Text::Words, recipe.words(), Recipe::set_words, cx))
                .child(self.classes(recipe, &[Class::Numbers], cx)),
        }
    }

    fn actions(&self, cx: &Context<Self>) -> Div {
        let look = self.look;
        div()
            .flex()
            .justify_end()
            .gap_2()
            .child(
                look.button("generator-copy", look.text(Text::Copy), Emphasis::Secondary)
                    .on_click(cx.listener(|generator, _, _, cx| generator.copy(cx))),
            )
            .child(
                look.button("generator-use", look.text(self.action), Emphasis::Primary)
                    .on_click(cx.listener(|generator, _, _, cx| {
                        cx.emit(Event::Generated(generator.preview.clone()))
                    })),
            )
    }
}

impl Render for Generator {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let recipe = recipe(cx);
        div()
            .px_3()
            .py_1()
            .flex()
            .flex_col()
            .gap_2p5()
            .child(self.mode(&recipe, cx))
            .child(self.preview(cx))
            .child(self.options(&recipe, cx))
            .child(self.actions(cx))
    }
}
