use super::{
    Customize,
    browser::{Browser, Popover},
    menu::{divider, heading},
    surface::panel,
};
use crate::config::{
    Choosable, Layout,
    blueprint::Draft,
    desktop::{Block, Chrome, Desktop, Input, Shift},
};
use gpui::{Context, Div, Keystroke, Stateful, Subscription, Window, div, prelude::*, px, rgba};
use magpie_engine::{config::Blueprint, file};
use std::{fs::File, io::Read};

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

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Layout,
    Menus,
    Input,
    Blueprints,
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
    fn new(current: Draft) -> Self {
        Self {
            current,
            undo: Vec::new(),
            redo: Vec::new(),
            section: Section::Layout,
            capture: None,
            message: "",
        }
    }

    fn preview_blueprint(&mut self, bytes: Option<&[u8]>) {
        self.section = Section::Blueprints;
        self.message = match bytes.and_then(|bytes| self.current.preview(bytes).ok()) {
            None => "Invalid or unreadable Blueprint (1 MB max)",
            Some(next) if next == self.current => "No supported changes",
            Some(next) => {
                self.edit(|draft| *draft = next);
                "Preview only. Apply to save or Undo to revert."
            }
        };
    }

    pub fn theme(&self) -> crate::config::Theme {
        self.current.theme
    }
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
            self.message = "";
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
        self.popover = Some(Popover::Studio(Box::new(Studio::new(Draft::new(
            self.settings(),
        )))));
        cx.notify();
    }

    fn apply_studio(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Popover::Studio(studio)) = self.popover.take() else {
            return;
        };
        self.focus.focus(window);
        let previous = Draft::new(self.settings());
        if studio.current != previous {
            self.change_settings(|settings| studio.current.apply(settings), cx);
            self.show_undo_customization(previous, cx);
        }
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

    fn export_blueprint(&mut self, cx: &mut Context<Self>) {
        let Some(Popover::Studio(studio)) = &self.popover else {
            return;
        };
        let Ok(bytes) = studio.current.export() else {
            self.show_notice("Could not create Blueprint".into(), cx);
            return;
        };
        let folder =
            crate::webview::default_downloads().unwrap_or_else(|| self.store.folder().to_owned());
        let file_name = format!("Magpie{}", Blueprint::EXTENSION);
        let chosen = cx.prompt_for_new_path(&folder, Some(&file_name));
        cx.spawn(async move |browser, cx| {
            let Some(path) = chosen.await.ok().and_then(Result::ok).flatten() else {
                return;
            };
            let message = cx
                .background_executor()
                .spawn(async move {
                    if !path
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .ends_with(Blueprint::EXTENSION)
                    {
                        return "Use a .magpie-blueprint.json filename";
                    }
                    match file::replace(&path, &bytes) {
                        Ok(()) => "Blueprint saved",
                        Err(_) => "Could not save Blueprint",
                    }
                })
                .await;
            let _ = browser.update(cx, |browser, cx| browser.show_notice(message.into(), cx));
        })
        .detach();
    }

    fn import_blueprint(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |browser, cx| {
            let paths = picked.await.ok().and_then(Result::ok).flatten();
            let Some(path) = paths.and_then(|paths| paths.into_iter().next()) else {
                return;
            };
            let bytes = cx
                .background_executor()
                .spawn(async move {
                    const LIMIT: u64 = 1024 * 1024;
                    let mut bytes = Vec::new();
                    File::open(path)
                        .ok()?
                        .take(LIMIT + 1)
                        .read_to_end(&mut bytes)
                        .ok()?;
                    (bytes.len() <= LIMIT as usize).then_some(bytes)
                })
                .await;
            let _ = browser.update(cx, |browser, cx| {
                let Some(Popover::Studio(studio)) = &mut browser.popover else {
                    return;
                };
                studio.preview_blueprint(bytes.as_deref());
                cx.notify();
            });
        })
        .detach();
    }

    fn blueprint_controls(&self, studio: &Studio, cx: &mut Context<Self>) -> Div {
        let mut body = div()
            .text_xs()
            .px_1()
            .child("Share the theme, sidebar side and supported menu and toolbar actions.")
            .child(
                row("")
                    .child(
                        self.control("export-blueprint", "Export", false)
                            .on_click(cx.listener(|b, _, _, cx| b.export_blueprint(cx))),
                    )
                    .child(
                        self.control("import-blueprint", "Import", true)
                            .on_click(cx.listener(|b, _, _, cx| b.import_blueprint(cx))),
                    ),
            );
        let saved = self.settings();
        let draft = &studio.current;
        if draft.theme != saved.theme {
            body = body.child(row(format!(
                "Theme: {} to {}",
                saved.theme.label(),
                draft.theme.label()
            )));
        }
        if draft.layout.sidebar_side != saved.layout.sidebar_side {
            body = body.child(row(format!(
                "Sidebar: {} to {}",
                saved.layout.sidebar_side.label(),
                draft.layout.sidebar_side.label()
            )));
        }
        if draft.desktop.actions != saved.desktop.actions {
            body = body.child(heading("New action order", self.colors()));
            for (item, toolbar) in draft.desktop.actions.entries() {
                body = body.child(row(self.action_name(item)).child(if toolbar {
                    "Toolbar"
                } else {
                    "Menu"
                }));
            }
        }
        body
    }

    pub(super) fn studio(&self, studio: &Studio, cx: &mut Context<Self>) -> Div {
        let mut sections = div().flex().gap_1();
        for (section, label) in [
            (Section::Layout, "Layout"),
            (Section::Menus, "Menus"),
            (Section::Input, "Input"),
            (Section::Blueprints, "Blueprints"),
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
            Section::Blueprints => self.blueprint_controls(studio, cx),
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
    fn blueprint_preview_undo_preserves_unapplied_edits_and_failed_imports() {
        let mut studio = Studio::new(Draft::new(&crate::config::Settings::default()));
        studio.edit(|draft| draft.desktop.geometry(13, 4));
        let before = studio.current.clone();
        let mut incoming = before.clone();
        incoming.layout.sidebar_side = crate::config::Side::Right;
        incoming.theme = crate::config::Theme::Dark;
        studio.preview_blueprint(Some(&incoming.export().unwrap()));
        assert_eq!(studio.current, incoming);
        studio.preview_blueprint(Some(b"not a blueprint"));
        assert_eq!(studio.current, incoming);
        studio.history(false);
        assert_eq!(studio.current, before);
        studio.history(true);
        assert_eq!(studio.current, incoming);
    }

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
