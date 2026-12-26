use super::{
    Customize,
    browser::{Browser, Popover},
    menu::{divider, heading},
    surface::panel,
};
use crate::config::{
    Layout,
    desktop::{Block, Chrome, Desktop, Input, Shift},
};
use gpui::{Context, Div, Keystroke, Stateful, Subscription, Window, div, prelude::*, px, rgba};

const KEYS: &[(&str, &str)] = &[
    ("ctrl-t", "New tab"),
    ("ctrl-n", "New window"),
    ("ctrl-shift-n", "Private window"),
    ("ctrl-l", "Address"),
    ("ctrl-b", "Sidebar"),
    ("ctrl-f", "Find"),
    ("ctrl-p", "Print"),
    ("ctrl-h", "History"),
    ("ctrl-shift-o", "Bookmarks"),
    ("ctrl-shift-t", "Reopen closed"),
    ("alt-r", "Reader"),
    ("ctrl-w", "Close tab"),
    ("ctrl-shift-\\", "Split"),
    ("ctrl-,", "Settings"),
];

pub(super) fn conflict(input: &Input, source: &str, target: &str) -> bool {
    if !KEYS.iter().any(|(key, _)| *key == source) {
        return true;
    }
    if source == target {
        return false;
    }
    let Ok(key) = Keystroke::parse(target) else {
        return true;
    };
    let supported = key.key.len() == 1 && key.key.bytes().all(|c| c.is_ascii_alphanumeric());
    !supported
        || (!key.modifiers.control && !key.modifiers.alt)
        || key.modifiers.platform
        || key.modifiers.function
        || key.unparse() != target
        || input
            .keys
            .iter()
            .any(|(other, value)| other != source && value == target)
        || super::default_bindings()
            .into_iter()
            .chain(super::field::bindings())
            .any(|binding| binding.match_keystrokes(std::slice::from_ref(&key)) == Some(false))
}

#[derive(Clone, PartialEq)]
struct Draft {
    layout: Layout,
    desktop: Desktop,
}

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Layout,
    Menus,
    Input,
}

pub struct Studio {
    current: Draft,
    undo: Vec<Draft>,
    redo: Vec<Draft>,
    section: Section,
    capture: Option<(&'static str, Subscription)>,
    message: &'static str,
}

impl Studio {
    pub fn layout(&self) -> Layout {
        self.current.layout
    }
    pub fn desktop(&self) -> &Desktop {
        &self.current.desktop
    }
    pub fn cancel_capture(&mut self) -> bool {
        self.capture.take().is_some()
    }
    fn edit(&mut self, edit: impl FnOnce(&mut Draft)) {
        let before = self.current.clone();
        edit(&mut self.current);
        if before != self.current {
            self.undo.push(before);
            self.redo.clear();
        }
        self.message = "";
    }
    fn history(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(next) = from.pop() {
            to.push(std::mem::replace(&mut self.current, next));
        }
    }
}

fn row(label: impl Into<gpui::SharedString>) -> Div {
    div()
        .flex()
        .flex_none()
        .h(px(34.))
        .items_center()
        .gap_1()
        .child(div().flex_1().min_w_0().truncate().child(label.into()))
}

impl Browser {
    pub(super) fn customize_action(
        &mut self,
        _: &Customize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.customize(window, cx);
    }
    pub(super) fn customize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window);
        let current = Draft {
            layout: self.settings().layout,
            desktop: self.settings().desktop.clone(),
        };
        self.popover = Some(Popover::Studio(Box::new(Studio {
            current,
            undo: Vec::new(),
            redo: Vec::new(),
            section: Section::Layout,
            capture: None,
            message: "",
        })));
        cx.notify();
    }

    fn apply_studio(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Popover::Studio(studio)) = self.popover.take() else {
            return;
        };
        self.focus.focus(window);
        self.change_settings(
            |settings| {
                settings.layout = studio.current.layout;
                settings.desktop = studio.current.desktop;
            },
            cx,
        );
    }

    fn control(
        &self,
        id: impl Into<gpui::ElementId>,
        label: impl Into<gpui::SharedString>,
        selected: bool,
    ) -> Stateful<Div> {
        let colors = self.colors();
        div()
            .id(id)
            .rounded_md()
            .cursor_pointer()
            .px_2()
            .py_1()
            .text_xs()
            .when(selected, |b| b.bg(rgba(colors.row_active)))
            .hover(move |b| b.bg(rgba(colors.row_hover)))
            .child(label.into())
    }

    fn edit_button(
        &self,
        id: impl Into<gpui::ElementId>,
        label: &'static str,
        selected: bool,
        edit: impl Fn(&mut Studio) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.control(id, label, selected)
            .on_click(cx.listener(move |browser, _, _, cx| {
                if let Some(Popover::Studio(studio)) = &mut browser.popover {
                    studio.cancel_capture();
                    edit(studio);
                    cx.notify();
                }
            }))
    }

    fn layout_controls(&self, cx: &mut Context<Self>) -> Div {
        let mut body = div().child(heading("Chrome", self.colors()));
        for (mode, label) in [
            (Chrome::Left, "Left Sidebar"),
            (Chrome::Right, "Right Sidebar"),
            (Chrome::Top, "Top Tabs"),
            (Chrome::Zen, "Zen"),
        ] {
            body = body.child(self.edit_button(
                label,
                label,
                self.layout().chrome() == mode,
                move |studio| studio.edit(|draft| draft.layout.set_chrome(mode)),
                cx,
            ));
        }
        if self.layout().chrome() != Chrome::Zen {
            for (index, (label, value)) in [
                ("Frame inset", self.desktop().inset()),
                ("Page corners", self.desktop().radius()),
            ]
            .into_iter()
            .enumerate()
            {
                let mut line = row(format!("{label}   {value} px"));
                for (id, delta) in [("-", -1), ("+", 1)] {
                    line = line.child(self.edit_button(
                        (id, index),
                        id,
                        false,
                        move |studio| {
                            studio.edit(|draft| {
                                let d = &mut draft.desktop;
                                if index == 0 {
                                    d.geometry(d.inset() + delta, d.radius());
                                } else {
                                    d.geometry(d.inset(), d.radius() + delta);
                                }
                            })
                        },
                        cx,
                    ));
                }
                body = body.child(line);
            }
        }
        body = body.child(heading("Sidebar blocks", self.colors()));
        for (index, (block, hidden)) in self.desktop().blocks.entries().enumerate() {
            let label = match block {
                Block::Favorites => "Favorites",
                Block::Pinned => "Pinned",
                Block::Today => "Today",
                Block::Player => "Mini Player",
                Block::Library => "Library",
            };
            body = body.child(
                row(label)
                    .child(self.edit_button(
                        ("hide", index),
                        if hidden { "Hidden" } else { "Shown" },
                        !hidden,
                        move |s| s.edit(|d| d.desktop.blocks.toggle(block)),
                        cx,
                    ))
                    .children(self.move_buttons(
                        index,
                        move |draft, step| draft.desktop.blocks.move_by(block, step),
                        cx,
                    )),
            );
        }
        body.child(self.edit_button(
            "reset-layout",
            "Reset layout",
            false,
            |s| {
                s.edit(|draft| {
                    let input = std::mem::take(&mut draft.desktop.input);
                    draft.layout = Layout::default();
                    draft.desktop = Desktop::default();
                    draft.desktop.input = input;
                })
            },
            cx,
        ))
    }

    fn move_buttons(
        &self,
        index: usize,
        change: impl Fn(&mut Draft, isize) + Copy + 'static,
        cx: &mut Context<Self>,
    ) -> Vec<Stateful<Div>> {
        [("Up", -1), ("Down", 1)]
            .into_iter()
            .map(|(label, step)| {
                self.edit_button(
                    (label, index),
                    label,
                    false,
                    move |s| s.edit(|draft| change(draft, step)),
                    cx,
                )
            })
            .collect()
    }

    fn menu_controls(&self, cx: &mut Context<Self>) -> Div {
        let mut body = div();
        for (index, (action, quick)) in self.desktop().actions.entries().enumerate() {
            body = body.child(
                row(self.action_name(action))
                    .child(self.edit_button(
                        ("zone", index),
                        if quick { "Toolbar" } else { "Menu" },
                        quick,
                        move |s| s.edit(|d| d.desktop.actions.toggle(action)),
                        cx,
                    ))
                    .children(self.move_buttons(
                        index,
                        move |draft, step| draft.desktop.actions.move_by(action, step),
                        cx,
                    )),
            );
        }
        body
    }

    fn capture_binding(&mut self, source: &'static str, window: &Window, cx: &mut Context<Self>) {
        let Some(Popover::Studio(studio)) = &mut self.popover else {
            return;
        };
        let view = cx.weak_entity();
        let id = window.window_handle().window_id();
        let sub = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle().window_id() != id {
                return;
            }
            cx.stop_propagation();
            let _ = view.update(cx, |browser, cx| {
                let Some(Popover::Studio(studio)) = &mut browser.popover else {
                    return;
                };
                studio.cancel_capture();
                let key = event.keystroke.unparse();
                if key == "escape" {
                    studio.message = "";
                } else if conflict(&studio.desktop().input, source, &key) {
                    studio.message = "Shortcut reserved or already in use";
                } else {
                    studio.edit(|d| {
                        let keys = &mut d.desktop.input.keys;
                        if source == key {
                            keys.remove(source);
                        } else {
                            keys.insert(source.to_owned(), key);
                        }
                    });
                }
                cx.notify();
            });
        });
        studio.capture = Some((source, sub));
        studio.message = "Press Ctrl or Alt with a letter or number";
        cx.notify();
    }

    fn input_controls(&self, studio: &Studio, cx: &mut Context<Self>) -> Div {
        let input = &studio.desktop().input;
        let mut body = div().child(heading("Shift + click", self.colors()));
        for (value, label) in [
            (Shift::Peek, "Peek"),
            (Shift::Split, "Split"),
            (Shift::Background, "Background tab"),
        ] {
            body = body.child(self.edit_button(
                label,
                label,
                input.shift == value,
                move |s| s.edit(|d| d.desktop.input.shift = value),
                cx,
            ));
        }
        body = body
            .child(row("Middle-click").child(self.edit_button(
                "middle",
                if input.middle_foreground {
                    "Foreground tab"
                } else {
                    "Background tab"
                },
                true,
                |s| {
                    s.edit(|d| {
                        d.desktop.input.middle_foreground = !d.desktop.input.middle_foreground
                    })
                },
                cx,
            )))
            .child(heading("Keymap", self.colors()))
            .child(
                div()
                    .flex()
                    .child(self.edit_button(
                        "default-keys",
                        "Reset",
                        false,
                        |s| s.edit(|d| d.desktop.input.keys.clear()),
                        cx,
                    ))
                    .child(self.edit_button(
                        "compact-keys",
                        "Compact",
                        false,
                        |s| {
                            s.edit(|d| {
                                d.desktop.input.keys = [
                                    ("ctrl-b".to_owned(), "alt-b".to_owned()),
                                    ("ctrl-l".to_owned(), "alt-l".to_owned()),
                                    ("ctrl-f".to_owned(), "alt-f".to_owned()),
                                ]
                                .into()
                            })
                        },
                        cx,
                    )),
            );
        for &(key, label) in KEYS {
            let chord = input.keys.get(key).map(String::as_str).unwrap_or(key);
            body = body.child(
                row(label).child(
                    self.control(
                        key,
                        chord.replace('-', "+").to_uppercase(),
                        studio
                            .capture
                            .as_ref()
                            .is_some_and(|(source, _)| *source == key),
                    )
                    .on_click(cx.listener(move |browser, _, window, cx| {
                        browser.capture_binding(key, window, cx)
                    })),
                ),
            );
        }
        body
    }

    pub(super) fn studio(&self, studio: &Studio, cx: &mut Context<Self>) -> Div {
        let mut sections = div().flex().gap_1();
        for (section, label) in [
            (Section::Layout, "Layout"),
            (Section::Menus, "Menus"),
            (Section::Input, "Input"),
        ] {
            sections = sections.child(self.edit_button(
                label,
                label,
                studio.section == section,
                move |s| s.section = section,
                cx,
            ));
        }
        let body = match studio.section {
            Section::Layout => self.layout_controls(cx),
            Section::Menus => self.menu_controls(cx),
            Section::Input => self.input_controls(studio, cx),
        };
        panel(self.colors())
            .w(px(320.))
            .max_h_full()
            .p_2()
            .gap_1()
            .child(row("Customize Magpie").child(heading("All windows", self.colors())))
            .child(sections)
            .child(divider(self.colors()))
            .child(
                div()
                    .id(("studio-scroll", studio.section as usize))
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(body),
            )
            .when(!studio.message.is_empty(), |body| {
                body.child(heading(studio.message, self.colors()))
            })
            .child(divider(self.colors()))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(self.edit_button("undo", "Undo", false, |s| s.history(false), cx))
                    .child(self.edit_button("redo", "Redo", false, |s| s.history(true), cx))
                    .child(
                        self.control("cancel", "Cancel", false).on_click(
                            cx.listener(|b, _, window, cx| b.dismiss_popover(window, cx)),
                        ),
                    )
                    .child(
                        self.control("apply", "Apply", true)
                            .on_click(cx.listener(|b, _, window, cx| b.apply_studio(window, cx))),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_conflicts_include_reserved_and_overridden_shortcuts() {
        let mut input = Input::default();
        assert!(conflict(&input, "ctrl-f", "ctrl-p"));
        assert!(conflict(&input, "ctrl-f", "ctrl-shift-f12"));
        assert!(!conflict(&input, "ctrl-f", "alt-f"));
        input.keys.insert("ctrl-f".into(), "alt-f".into());
        assert!(conflict(&input, "ctrl-p", "alt-f"));
        assert!(
            super::super::page_bindings(&input)
                .iter()
                .any(|b| b.keystrokes()[0].unparse() == "alt-f")
        );
    }
}
