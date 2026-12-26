use std::ops::Range;

use gpui::{
    AnyElement, AppContext, Context, Div, Entity, Focusable, Stateful, Subscription, Window, div,
    prelude::*, px, relative, rgba, uniform_list,
};
use url::Url;

use super::{
    browser::{Browser, Popover},
    downloads::show_in_folder,
    field::Field,
    icon::Icon,
    sidebar::Density,
    surface::{CONTROL_CORNER_PX, PANEL_CORNER_PX, panel, text_button},
    tab::row_button,
    toolbar::icon_button,
};
use crate::{
    locale::Text,
    storage::{
        clock::Epoch,
        library::{Entry, QueueEdit, Section, Target},
        session::Direction,
    },
    webview::media::{Control, Playback},
};

pub struct Drawer {
    section: Section,
    search: Entity<Field>,
    results: Vec<Entry>,
    _changes: Subscription,
}

fn age(when: Epoch) -> String {
    let minutes = Epoch::now().since(when).as_secs() / 60;
    match minutes {
        0 => "Just now".into(),
        1..60 => format!("{minutes}m ago"),
        60..1440 => format!("{}h ago", minutes / 60),
        _ => format!("{}d ago", minutes / 1440),
    }
}

impl Browser {
    fn refresh_library(&mut self, cx: &mut Context<Self>) {
        let Some(Popover::Library(drawer)) = &mut self.popover else {
            return;
        };
        drawer.results = self.store.library(
            drawer.section,
            drawer.search.read(cx).text(),
            self.downloads.read(cx).files(),
        );
        cx.notify();
    }

    pub(super) fn refresh_library_downloads(&mut self, cx: &mut Context<Self>) {
        if matches!(&self.popover, Some(Popover::Library(drawer)) if drawer.section == Section::Downloads)
        {
            self.refresh_library(cx);
        }
    }

    fn show_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| Field::new("Search library", "", cx));
        let changes = cx.observe(&search, |browser, _, cx| browser.refresh_library(cx));
        search.focus_handle(cx).focus(window);
        self.popover = Some(Popover::Library(Drawer {
            section: Section::Archive,
            search,
            results: Vec::new(),
            _changes: changes,
        }));
        self.refresh_library(cx);
    }

    pub(super) fn library_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let hover = colors.row_hover;
        div()
            .id("library")
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .h(px(28.))
            .px_1p5()
            .gap_1()
            .text_xs()
            .text_color(rgba(colors.muted))
            .rounded(px(CONTROL_CORNER_PX))
            .hover(move |button| button.bg(rgba(hover)))
            .on_click(cx.listener(|browser, _, window, cx| browser.show_library(window, cx)))
            .child(Icon::BookOpen.tinted(rgba(colors.muted)))
            .when(
                self.density() == Density::Roomy && self.sidebar_width_px() >= 240.,
                |button| button.child("Library"),
            )
    }

    fn sections(&self, selected: Section, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let hover = colors.row_hover;
        let sections = [
            (Section::Archive, "Archive"),
            (Section::Downloads, self.text(Text::Downloads)),
            (Section::Bookmarks, self.text(Text::Bookmarks)),
            (Section::History, self.text(Text::History)),
            (Section::PlayLater, "Play Later"),
        ];
        div()
            .flex()
            .flex_wrap()
            .gap_1()
            .text_xs()
            .children(sections.into_iter().map(|(section, label)| {
                div()
                    .id(label)
                    .px_2()
                    .py_1()
                    .rounded(px(CONTROL_CORNER_PX))
                    .when(section == selected, |tab| tab.bg(rgba(colors.row_active)))
                    .when(section != selected, |tab| {
                        tab.text_color(rgba(colors.muted))
                            .hover(move |tab| tab.bg(rgba(hover)))
                    })
                    .on_click(cx.listener(move |browser, _, window, cx| {
                        if let Some(Popover::Library(drawer)) = &mut browser.popover {
                            drawer.section = section;
                            drawer.search.focus_handle(cx).focus(window);
                            browser.refresh_library(cx);
                        }
                    }))
                    .child(label)
            }))
    }

    pub(super) fn edit_queue(&mut self, edit: QueueEdit, cx: &mut Context<Self>) {
        if self.store.queue_edit(edit) {
            self.refresh_library(cx);
        }
    }

    fn save_button(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let tab = self.current().active_tab()?;
        let link = self.store.play_later_link(tab.url(), tab.title())?;
        Some(
            text_button("save-later", "Save current tab", self.colors()).on_click(cx.listener(
                move |browser, _, _, cx| {
                    browser.edit_queue(QueueEdit::Save(link.clone()), cx);
                },
            )),
        )
    }

    fn queue_buttons(&self, index: usize, url: &str, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let buttons = [
            (Icon::ChevronUp, "up", Some(Direction::Backward)),
            (Icon::ChevronDown, "down", Some(Direction::Forward)),
            (Icon::Trash, "remove", None),
        ];
        div()
            .flex()
            .gap_1()
            .children(buttons.into_iter().map(|(icon, name, direction)| {
                let url = url.to_owned();
                row_button((name, index), icon.tinted(rgba(colors.muted)), colors).on_click(
                    cx.listener(move |browser, _, _, cx| {
                        cx.stop_propagation();
                        let edit = match direction {
                            Some(direction) => QueueEdit::Move(url.clone(), direction),
                            None => QueueEdit::Remove(url.clone()),
                        };
                        browser.edit_queue(edit, cx);
                    }),
                )
            }))
    }

    fn play_saved(&mut self, url: &str, cx: &mut Context<Self>) {
        let existing = self
            .store
            .session
            .spaces
            .iter()
            .flat_map(|space| space.tabs())
            .find(|tab| self.media_url(tab.id, cx).as_deref() == Some(url))
            .map(|tab| tab.id);
        if let Some(id) = existing {
            self.player.release();
            if self.media_playback(id, cx) == Some(Playback::Paused) {
                self.control_media(id, Control::Toggle, cx);
            } else {
                self.player.hold(id);
            }
            cx.notify();
            return;
        }
        let open = self
            .current()
            .tabs()
            .find(|tab| tab.url() == url)
            .map(|tab| tab.id);
        if let Some(id) = open {
            self.activate(id, cx);
            return;
        }
        if let Ok(url) = Url::parse(url) {
            self.open_in_new_tab(url, cx);
        }
    }

    fn open_entry(&mut self, entry: &Entry, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_popover(window, cx);
        match &entry.target {
            Target::Restore(id, _) => self.restore(*id, cx),
            Target::File(path) => show_in_folder(path),
            Target::Downloads => self.toggle_downloads(window, cx),
            Target::Play => self.play_saved(&entry.link.url, cx),
            Target::Page => {
                if let Ok(url) = Url::parse(&entry.link.url) {
                    self.open_in_new_tab(url, cx);
                }
            }
        }
    }

    fn library_row(&self, index: usize, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let colors = self.colors();
        let hover = colors.row_hover;
        let muted = rgba(colors.muted);
        let url = &entry.link.url;
        let title = if entry.link.title.is_empty() {
            url
        } else {
            &entry.link.title
        };
        let (icon, detail) = match entry.target {
            Target::Restore(_, when) => (Icon::History, format!("{} · {url}", age(when))),
            Target::File(_) => (Icon::FolderOpen, url.clone()),
            Target::Downloads => (Icon::Download, url.clone()),
            Target::Play => (Icon::Play, url.clone()),
            Target::Page => (Icon::Globe, url.clone()),
        };
        let item = entry.clone();
        div()
            .id(("library-row", index))
            .w_full()
            .flex()
            .items_center()
            .h(px(46.))
            .gap_2()
            .px_2()
            .rounded(px(CONTROL_CORNER_PX))
            .hover(move |row| row.bg(rgba(hover)))
            .on_click(
                cx.listener(move |browser, _, window, cx| browser.open_entry(&item, window, cx)),
            )
            .child(icon.tinted(muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().child(title.clone()))
                    .child(div().truncate().text_xs().text_color(muted).child(detail)),
            )
            .when(matches!(entry.target, Target::Play), |row| {
                row.child(self.queue_buttons(index, url, cx))
            })
            .into_any_element()
    }

    fn library_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(Popover::Library(drawer)) = &self.popover else {
            return Vec::new();
        };
        range
            .filter_map(|index| Some(self.library_row(index, drawer.results.get(index)?, cx)))
            .collect()
    }

    pub(super) fn library_panel(&self, drawer: &Drawer, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let count = drawer.results.len();
        let empty = match (drawer.search.read(cx).is_empty(), drawer.section) {
            (false, _) => "No matches",
            (true, Section::Archive) => "No archived tabs",
            (true, Section::PlayLater) => "Save a video or audio tab to play it later.",
            (true, Section::Downloads) => self.text(Text::NoDownloadsYet),
            (true, Section::Bookmarks) => "No bookmarks",
            (true, Section::History) => "No recent visits",
        };
        let list = uniform_list(
            "library-results",
            count,
            cx.processor(|browser, range, _, cx| browser.library_rows(range, cx)),
        )
        .flex_1()
        .min_h_0();
        let header = div()
            .flex()
            .gap_2()
            .items_center()
            .px_2()
            .child(Icon::Search.tinted(rgba(colors.muted)))
            .child(div().flex_1().min_w_0().child(drawer.search.clone()))
            .child(icon_button("close-library", Icon::X, colors).on_click(
                cx.listener(|browser, _, window, cx| browser.dismiss_popover(window, cx)),
            ));
        let sheet = panel(colors)
            .size_full()
            .p_2()
            .gap_2()
            .text_sm()
            .child(header)
            .child(self.sections(drawer.section, cx))
            .when(drawer.section == Section::PlayLater, |sheet| {
                sheet.children(self.save_button(cx))
            })
            .when(count == 0, |sheet| {
                sheet.child(div().p_3().text_color(rgba(colors.muted)).child(empty))
            })
            .when(count > 0, |sheet| sheet.child(list));
        let anchor = self
            .cutouts
            .see_through(PANEL_CORNER_PX)
            .absolute()
            .bottom(px(8.))
            .w(px(440.))
            .max_w(relative(0.96))
            .h(px(424.))
            .max_h(relative(0.94));
        self.on_sidebar_side(anchor, 8.).child(sheet)
    }
}
