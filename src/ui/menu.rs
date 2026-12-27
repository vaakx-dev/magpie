use gpui::{AnyElement, Context, Div, SharedString, Stateful, Window, div, prelude::*, px, rgba};
use url::Url;

use super::{
    Find, NewPrivateWindow, NewTab, NewWindow, OpenDevTools, Print, SavePage, ToggleFullscreen,
    ToggleReader,
    browser::{Browser, Popover},
    command::Target,
    favicon::site_icon,
    icon::Icon,
    sidebar::tab_title,
    surface::{CONTROL_CORNER_PX, Colors, PANEL_PADDING_PX, ROW_HEIGHT_PX, panel, tint},
    toolbar::{BUTTON_PX, icon_button},
};
use crate::{
    address::display,
    config::{Switch, desktop::Action as DesktopAction},
    darkmode::Mode,
    internal::{Page, settings::Section},
    locale::Text,
    storage::{
        history::Visit,
        session::{Folder, FolderId, Pinned, Tab},
    },
    zoom::{Step, Zoom},
};
use magpie_engine::blocker::{site, web_site};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    History,
    ClosedTabs,
    Bookmarks,
    Folder(FolderId),
}

type Run = fn(&mut Browser, &mut Window, &mut Context<Browser>);

enum Action {
    Run { run: Run, shortcut: &'static str },
    Enter(Layer),
}

struct Item {
    id: &'static str,
    icon: Icon,
    label: Text,
    action: Action,
}

const ZOOM_LEVEL_WIDTH_PX: f32 = 48.0;
const DIVIDER_INSET_PX: f32 = 6.0;
const DIVIDER_SIDE_PX: f32 = DIVIDER_INSET_PX - PANEL_PADDING_PX;
const LIST_MAX_HEIGHT_PX: f32 = 420.0;
const RECENT_HISTORY_COUNT: usize = 15;
const REOPEN_CLOSED_TAB_SHORTCUT: &str = "Ctrl+Shift+T";

const NEW_TAB: Item = Item {
    id: "menu-new-tab",
    icon: Icon::SquarePlus,
    label: Text::NewTab,
    action: Action::Run {
        run: |browser, window, cx| browser.new_tab(&NewTab, window, cx),
        shortcut: "Ctrl+T",
    },
};

const NEW_WINDOW: Item = Item {
    id: "menu-new-window",
    icon: Icon::AppWindow,
    label: Text::NewWindow,
    action: Action::Run {
        run: |browser, window, cx| browser.new_window(&NewWindow, window, cx),
        shortcut: "Ctrl+N",
    },
};

const NEW_PRIVATE_WINDOW: Item = Item {
    id: "menu-new-private-window",
    icon: Icon::EyeOff,
    label: Text::NewPrivateWindow,
    action: Action::Run {
        run: |browser, window, cx| browser.new_private_window(&NewPrivateWindow, window, cx),
        shortcut: "Ctrl+Shift+N",
    },
};

const HISTORY: Item = Item {
    id: "menu-history",
    icon: Icon::History,
    label: Text::History,
    action: Action::Enter(Layer::History),
};

const BOOKMARKS: Item = Item {
    id: "menu-bookmarks",
    icon: Icon::Bookmark,
    label: Text::Bookmarks,
    action: Action::Enter(Layer::Bookmarks),
};

const RECENTLY_CLOSED_TABS: Item = Item {
    id: "menu-recently-closed-tabs",
    icon: Icon::RotateCw,
    label: Text::RecentlyClosedTabs,
    action: Action::Enter(Layer::ClosedTabs),
};

const CLEAR_RECENT_HISTORY: Item = Item {
    id: "menu-clear-recent-history",
    icon: Icon::Trash,
    label: Text::ClearRecentHistory,
    action: Action::Run {
        run: |browser, _, cx| browser.show_settings(Section::Privacy, cx),
        shortcut: "",
    },
};

const MANAGE_HISTORY: Item = Item {
    id: "menu-manage-history",
    icon: Icon::History,
    label: Text::ManageHistory,
    action: Action::Run {
        run: |browser, _, cx| browser.show_page(Page::History, cx),
        shortcut: "Ctrl+H",
    },
};

const REOPEN_ALL_TABS: Item = Item {
    id: "menu-reopen-all-tabs",
    icon: Icon::Layers,
    label: Text::ReopenAllTabs,
    action: Action::Run {
        run: |browser, _, cx| browser.reopen_all_closed(cx),
        shortcut: "",
    },
};

const MANAGE_BOOKMARKS: Item = Item {
    id: "menu-manage-bookmarks",
    icon: Icon::Bookmark,
    label: Text::ManageBookmarks,
    action: Action::Run {
        run: |browser, _, cx| browser.show_page(Page::Bookmarks, cx),
        shortcut: "",
    },
};

const SPLIT_VIEW: Item = Item {
    id: "menu-split-view",
    icon: Icon::Columns2,
    label: Text::SplitViewMenu,
    action: Action::Run {
        run: |browser, window, cx| browser.toggle_split(window, cx),
        shortcut: "Ctrl+Shift+\\",
    },
};

const FIND_IN_PAGE: Item = Item {
    id: "menu-find-in-page",
    icon: Icon::FileSearch,
    label: Text::FindInPageMenu,
    action: Action::Run {
        run: |browser, window, cx| browser.open_find(&Find, window, cx),
        shortcut: "Ctrl+F",
    },
};

const PRINT: Item = Item {
    id: "menu-print",
    icon: Icon::Printer,
    label: Text::Print,
    action: Action::Run {
        run: |browser, window, cx| browser.print(&Print, window, cx),
        shortcut: "Ctrl+P",
    },
};

const SAVE_PAGE: Item = Item {
    id: "menu-save-page",
    icon: Icon::FileDown,
    label: Text::SavePageAsMenu,
    action: Action::Run {
        run: |browser, window, cx| browser.save_page(&SavePage, window, cx),
        shortcut: "Ctrl+S",
    },
};

const DEVELOPER_TOOLS: Item = Item {
    id: "menu-developer-tools",
    icon: Icon::Code,
    label: Text::DeveloperToolsMenu,
    action: Action::Run {
        run: |browser, window, cx| browser.open_dev_tools(&OpenDevTools, window, cx),
        shortcut: "F12",
    },
};

const DOWNLOADS: Item = Item {
    id: "menu-downloads",
    icon: Icon::Download,
    label: Text::Downloads,
    action: Action::Run {
        run: |browser, _, cx| browser.show_page(Page::Downloads, cx),
        shortcut: "Ctrl+J",
    },
};

const PASSWORDS: Item = Item {
    id: "menu-passwords",
    icon: Icon::KeyRound,
    label: Text::Passwords,
    action: Action::Run {
        run: |browser, window, cx| browser.show_passwords(window, cx),
        shortcut: "",
    },
};

const SETTINGS: Item = Item {
    id: "menu-settings",
    icon: Icon::Settings,
    label: Text::Settings,
    action: Action::Run {
        run: |browser, _, cx| browser.show_page(Page::Settings, cx),
        shortcut: "Ctrl+,",
    },
};

const AD_BLOCKER: Item = Item {
    id: "menu-ad-blocker",
    icon: Icon::Shield,
    label: Text::AdBlocker,
    action: Action::Run {
        run: |browser, _, cx| browser.show_settings(Section::Privacy, cx),
        shortcut: "",
    },
};

const READER_MODE: Item = Item {
    id: "menu-reader-mode",
    icon: Icon::BookOpen,
    label: Text::ReaderMode,
    action: Action::Run {
        run: |browser, window, cx| browser.toggle_reader(&ToggleReader, window, cx),
        shortcut: "Alt+R",
    },
};

const FORCE_DARK_MODE: Item = Item {
    id: "menu-force-dark-mode",
    icon: Icon::Moon,
    label: Text::ForceDarkMode,
    action: Action::Run {
        run: |browser, _, cx| browser.show_settings(Section::AddOns, cx),
        shortcut: "",
    },
};

const CLEAR_BROWSING_DATA: Item = Item {
    id: "menu-clear-browsing-data",
    icon: Icon::Trash,
    label: Text::ClearBrowsingDataMenu,
    action: Action::Run {
        run: |browser, _, cx| browser.show_settings(Section::Privacy, cx),
        shortcut: "",
    },
};

fn rule(colors: &Colors) -> Div {
    div().h(px(1.0)).bg(rgba(colors.line))
}

pub(super) fn divider(colors: &Colors) -> Div {
    rule(colors).my_0p5().mx(px(DIVIDER_SIDE_PX))
}

fn underline(colors: &Colors) -> Div {
    rule(colors)
        .absolute()
        .top(px(ROW_HEIGHT_PX))
        .left(px(DIVIDER_SIDE_PX))
        .right(px(DIVIDER_SIDE_PX))
}

pub(super) fn heading(label: &'static str, colors: &Colors) -> Div {
    div()
        .px_2()
        .pt_1()
        .pb_0p5()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgba(colors.muted))
        .child(label)
}

fn shortcut(keys: &'static str, colors: &Colors) -> Div {
    div().text_xs().text_color(rgba(colors.muted)).child(keys)
}

fn chevron(colors: &Colors) -> impl IntoElement {
    Icon::ChevronRight.tinted(rgba(colors.muted))
}

fn zoom_level(zoom: Zoom, colors: &Colors) -> Stateful<Div> {
    let hover = colors.overlay;
    div()
        .id("menu-zoom-reset")
        .h(px(BUTTON_PX))
        .min_w(px(ZOOM_LEVEL_WIDTH_PX))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(CONTROL_CORNER_PX))
        .hover(move |level| level.bg(rgba(hover)))
        .child(zoom.to_string())
}

fn entry(leading: impl IntoElement, label: impl Into<SharedString>) -> Div {
    div()
        .h(px(ROW_HEIGHT_PX))
        .px_2()
        .flex()
        .items_center()
        .gap_2()
        .rounded(px(CONTROL_CORNER_PX))
        .child(leading)
        .child(div().flex_1().min_w_0().truncate().child(label.into()))
}

pub(super) fn line(icon: Icon, label: impl Into<SharedString>, colors: &Colors) -> Div {
    entry(icon.tinted(rgba(colors.muted)), label)
}

fn pressable(row: Stateful<Div>, colors: &Colors) -> Stateful<Div> {
    let hover = colors.overlay;
    row.cursor_pointer().hover(move |row| row.bg(rgba(hover)))
}

fn list(id: &'static str, rows: impl IntoIterator<Item = impl IntoElement>) -> Stateful<Div> {
    div()
        .id(id)
        .max_h(px(LIST_MAX_HEIGHT_PX))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_0p5()
        .children(rows)
}

fn section(label: &'static str, rows: Vec<Stateful<Div>>, colors: &Colors) -> Option<Div> {
    (!rows.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(heading(label, colors))
            .children(rows)
    })
}

impl Browser {
    pub(super) fn show_menu(&mut self, cx: &mut Context<Self>) {
        self.popover = Some(Popover::Menu(Vec::new()));
        cx.notify();
    }

    pub(super) fn menu_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        icon_button("menu", Icon::Menu, self.colors())
            .on_click(cx.listener(|browser, _, _, cx| browser.show_menu(cx)))
    }

    fn enter(&mut self, layer: Layer, cx: &mut Context<Self>) {
        let Some(Popover::Menu(layers)) = &mut self.popover else {
            return;
        };
        layers.push(layer);
        cx.notify();
    }

    fn pick(
        &self,
        row: Stateful<Div>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        pressable(row, self.colors()).on_click(cx.listener(move |browser, _, window, cx| {
            browser.dismiss_popover(window, cx);
            run(browser, window, cx);
        }))
    }

    fn drill(&self, row: Stateful<Div>, layer: Layer, cx: &mut Context<Self>) -> Stateful<Div> {
        pressable(row, self.colors())
            .on_click(cx.listener(move |browser, _, _, cx| browser.enter(layer, cx)))
            .child(chevron(self.colors()))
    }

    fn shortcut_hint(&self, keys: &'static str) -> Div {
        let source = keys.to_ascii_lowercase().replace('+', "-");
        let input = &self.settings().desktop.input;
        let Some(target) = input
            .keys
            .get(&source)
            .filter(|target| !super::studio::conflict(input, &source, target))
        else {
            return shortcut(keys, self.colors());
        };
        div()
            .text_xs()
            .text_color(rgba(self.colors().muted))
            .child(target.replace('-', "+").to_uppercase())
    }

    fn item(&self, item: Item, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let row = line(item.icon, self.text(item.label), colors).id(item.id);
        match item.action {
            Action::Run {
                run,
                shortcut: keys,
            } => self
                .pick(row, run, cx)
                .when(!keys.is_empty(), |row| row.child(self.shortcut_hint(keys))),
            Action::Enter(layer) => self.drill(row, layer, cx),
        }
    }

    fn favicon(&self, url: &str, cx: &mut Context<Self>) -> AnyElement {
        site_icon(&self.favicons, url, rgba(self.colors().muted), cx)
    }

    fn layer_header(&self, title: impl Into<SharedString>, cx: &mut Context<Self>) -> Div {
        let back = icon_button("menu-back", Icon::ChevronLeft, self.colors())
            .cursor_pointer()
            .on_click(cx.listener(|browser, _, window, cx| browser.step_back(window, cx)));
        let title = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_center()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(title.into());
        div()
            .relative()
            .h(px(ROW_HEIGHT_PX))
            .flex()
            .items_center()
            .child(back)
            .child(title)
            .child(div().flex_none().w(px(BUTTON_PX)))
            .child(underline(self.colors()))
    }

    fn subview(&self, title: impl Into<SharedString>, cx: &mut Context<Self>) -> Div {
        panel(self.colors()).child(self.layer_header(title, cx))
    }

    fn blocker_item(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let shield = self.runtime.shield();
        let page = self.active_page(cx).filter(|url| site(url).is_some());
        let item = self.item(AD_BLOCKER, cx);
        match (shield.enabled(), page) {
            (false, _) => item.child(shortcut(self.text(Text::Off), self.colors())),
            (true, None) => item,
            (true, Some(page)) => {
                let blocking = Switch::from(shield.active_on(&page));
                item.child(self.toggle(
                    "menu-ad-blocker-site",
                    blocking,
                    cx,
                    move |browser, _, cx| browser.toggle_shield(&page, cx),
                ))
            }
        }
    }

    fn dark_mode_item(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let item = self.item(FORCE_DARK_MODE, cx);
        let Some(page) = self.active_page(cx).filter(|url| web_site(url).is_some()) else {
            return item;
        };
        let dark = Switch::from(self.runtime.dark_mode().mode(&page) != Mode::Off);
        item.child(
            self.toggle("menu-dark-mode-site", dark, cx, |browser, _, cx| {
                browser.toggle_dark_mode(cx)
            }),
        )
    }

    fn split_item(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let ink = self.colors().text;
        self.item(SPLIT_VIEW, cx)
            .when(self.split_active(), |item| item.bg(tint(ink, 0x24)))
    }

    fn stepping(&self, button: Stateful<Div>, step: Step, cx: &mut Context<Self>) -> Stateful<Div> {
        button
            .cursor_pointer()
            .on_click(cx.listener(move |browser, _, _, cx| browser.step_zoom(step, cx)))
    }

    fn fullscreen_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        icon_button("menu-fullscreen", Icon::Maximize, self.colors())
            .cursor_pointer()
            .on_click(cx.listener(|browser, _, window, cx| {
                browser.dismiss_popover(window, cx);
                browser.toggle_fullscreen(&ToggleFullscreen, window, cx);
            }))
    }

    fn zoom_item(&self, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let zoom = self
            .active_view()
            .map_or(self.settings().default_zoom, |view| view.read(cx).zoom());
        let smaller = icon_button("menu-zoom-out", Icon::Minus, colors);
        let reset = zoom_level(zoom, colors);
        let larger = icon_button("menu-zoom-in", Icon::Plus, colors);
        line(Icon::ZoomIn, self.text(Text::Zoom), colors)
            .child(self.stepping(smaller, Step::Out, cx))
            .child(self.stepping(reset, Step::Reset, cx))
            .child(self.stepping(larger, Step::In, cx))
            .child(self.fullscreen_button(cx))
    }

    fn action_item(action: DesktopAction) -> Option<Item> {
        use DesktopAction::*;
        Some(match action {
            NewTab => NEW_TAB,
            NewWindow => NEW_WINDOW,
            Private => NEW_PRIVATE_WINDOW,
            History => HISTORY,
            Bookmarks => BOOKMARKS,
            Closed => Item {
                id: "menu-reopen",
                icon: Icon::RotateCw,
                label: Text::ReopenClosedTab,
                action: Action::Run {
                    run: |browser, _, cx| browser.reopen_closed(0, cx),
                    shortcut: REOPEN_CLOSED_TAB_SHORTCUT,
                },
            },
            Downloads => DOWNLOADS,
            Passwords => PASSWORDS,
            Split => SPLIT_VIEW,
            Find => FIND_IN_PAGE,
            Reader => READER_MODE,
            Print => PRINT,
            Save => SAVE_PAGE,
            Tools => DEVELOPER_TOOLS,
            Shield => AD_BLOCKER,
            Dark => FORCE_DARK_MODE,
            Zapper => return None,
            Clear => CLEAR_BROWSING_DATA,
            Settings => SETTINGS,
        })
    }

    pub(super) fn action_name(&self, action: DesktopAction) -> &'static str {
        Self::action_item(action)
            .map(|item| self.text(item.label))
            .unwrap_or("Element Zapper")
    }

    fn burger_row(&self, action: DesktopAction, cx: &mut Context<Self>) -> Stateful<Div> {
        match action {
            DesktopAction::Shield => self.blocker_item(cx),
            DesktopAction::Dark => self.dark_mode_item(cx),
            DesktopAction::Split => self.split_item(cx),
            _ => match Self::action_item(action) {
                Some(item) => self.item(item, cx),
                None => self.pick(
                    line(Icon::X, "Element Zapper", self.colors()).id("menu-zapper"),
                    |browser, _, cx| browser.start_zapper(cx),
                    cx,
                ),
            },
        }
    }

    fn run_quick(&mut self, action: DesktopAction, window: &mut Window, cx: &mut Context<Self>) {
        if action == DesktopAction::Dark {
            self.toggle_dark_mode(cx);
            return;
        }
        if action == DesktopAction::Shield
            && let Some(page) = self.active_page(cx).filter(|url| site(url).is_some())
        {
            self.toggle_shield(&page, cx);
            return;
        }
        match Self::action_item(action).map(|item| item.action) {
            Some(Action::Run { run, .. }) => run(self, window, cx),
            Some(Action::Enter(layer)) => {
                self.show_menu(cx);
                self.enter(layer, cx);
            }
            None => self.start_zapper(cx),
        }
    }

    pub(super) fn quick_actions(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let buttons = self
            .desktop()
            .actions
            .entries()
            .filter(|(_, quick)| *quick)
            .map(|(action, _)| {
                if action == DesktopAction::Downloads
                    && let Some(button) = self.downloads_button(cx)
                {
                    return button;
                }
                let (id, icon) = Self::action_item(action)
                    .map(|item| (item.id, item.icon))
                    .unwrap_or(("quick-zapper", Icon::X));
                icon_button(id, icon, self.colors()).flex_none().on_click(
                    cx.listener(move |browser, _, window, cx| {
                        browser.run_quick(action, window, cx)
                    }),
                )
            })
            .collect::<Vec<_>>();
        (!buttons.is_empty()).then(|| {
            div()
                .id("quick-actions")
                .flex()
                .min_w_0()
                .flex_shrink()
                .overflow_x_scroll()
                .children(buttons)
        })
    }

    fn root_view(&self, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let rows = self
            .desktop()
            .actions
            .entries()
            .filter(|(_, quick)| !quick)
            .map(|(action, _)| self.burger_row(action, cx))
            .collect::<Vec<_>>();
        panel(colors)
            .child(self.zoom_item(cx))
            .child(divider(colors))
            .children(rows)
            .child(divider(colors))
            .child(self.pick(
                line(Icon::Settings, "Customize Magpie", colors).id("customize"),
                |browser, window, cx| browser.customize(window, cx),
                cx,
            ))
    }

    fn closed_tabs_item(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        match self.closed.is_empty() {
            true => line(
                RECENTLY_CLOSED_TABS.icon,
                self.text(Text::RecentlyClosedTabs),
                colors,
            )
            .id(RECENTLY_CLOSED_TABS.id)
            .text_color(rgba(colors.faint))
            .child(Icon::ChevronRight.tinted(rgba(colors.faint))),
            false => self.item(RECENTLY_CLOSED_TABS, cx),
        }
    }

    fn visit_row(
        &self,
        index: usize,
        visit: &Visit,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let url = Url::parse(&visit.url).ok()?;
        let title = match visit.title.is_empty() {
            true => display(&visit.url),
            false => visit.title.clone(),
        };
        let row = entry(self.favicon(&visit.url, cx), title).id(("menu-visit", index));
        Some(self.pick(
            row,
            move |browser, _, cx| browser.open(url.clone(), Target::Current, cx),
            cx,
        ))
    }

    fn history_view(&self, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let visits: Vec<Stateful<Div>> = self
            .store
            .history()
            .recent(RECENT_HISTORY_COUNT)
            .into_iter()
            .enumerate()
            .filter_map(|(index, visit)| self.visit_row(index, visit, cx))
            .collect();
        self.subview(self.text(Text::History), cx)
            .child(self.closed_tabs_item(cx))
            .child(self.item(CLEAR_RECENT_HISTORY, cx))
            .when(!visits.is_empty(), |view| {
                view.child(divider(colors))
                    .child(heading(self.text(Text::RecentHistory), colors))
                    .child(list("menu-recent-history", visits))
            })
            .child(divider(colors))
            .child(self.item(MANAGE_HISTORY, cx))
    }

    fn closed_tab_row(&self, index: usize, tab: &Tab, cx: &mut Context<Self>) -> Stateful<Div> {
        let row = entry(self.favicon(tab.url(), cx), tab_title(tab)).id(("menu-closed-tab", index));
        self.pick(
            row,
            move |browser, _, cx| browser.reopen_closed(index, cx),
            cx,
        )
        .when(index == 0, |row| {
            row.child(self.shortcut_hint(REOPEN_CLOSED_TAB_SHORTCUT))
        })
    }

    fn closed_tabs_view(&self, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let rows: Vec<Stateful<Div>> = self
            .closed
            .newest_first()
            .enumerate()
            .map(|(index, closed)| self.closed_tab_row(index, &closed.tab, cx))
            .collect();
        self.subview(self.text(Text::RecentlyClosedTabs), cx)
            .child(list("menu-closed-tabs", rows))
            .child(divider(colors))
            .child(self.item(REOPEN_ALL_TABS, cx))
    }

    fn favorite_row(&self, index: usize, tab: &Tab, cx: &mut Context<Self>) -> Stateful<Div> {
        let row =
            entry(self.favicon(tab.root_url(), cx), tab_title(tab)).id(("menu-favorite", index));
        self.pick(
            row,
            move |browser, _, cx| browser.open_favorite(index, Target::Current, cx),
            cx,
        )
    }

    fn pinned_tab_row(&self, tab: &Tab, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = tab.id;
        let row = entry(self.favicon(tab.url(), cx), tab_title(tab)).id(("menu-pinned-tab", id.0));
        self.pick(row, move |browser, _, cx| browser.activate(id, cx), cx)
    }

    fn folder_entry(&self, folder: &Folder, cx: &mut Context<Self>) -> Stateful<Div> {
        let row =
            line(Icon::Folder, folder.name.clone(), self.colors()).id(("menu-folder", folder.id.0));
        self.drill(row, Layer::Folder(folder.id), cx)
    }

    fn pinned_entries(&self, items: &[Pinned], cx: &mut Context<Self>) -> Vec<Stateful<Div>> {
        items
            .iter()
            .map(|item| match item {
                Pinned::Tab(tab) => self.pinned_tab_row(tab, cx),
                Pinned::Folder(folder) => self.folder_entry(folder, cx),
            })
            .collect()
    }

    fn bookmarks_view(&self, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let space = self.current();
        let favorites: Vec<Stateful<Div>> = self
            .store
            .session
            .active_favorites()
            .iter()
            .enumerate()
            .map(|(index, link)| self.favorite_row(index, link, cx))
            .collect();
        let pinned = self.pinned_entries(&space.pinned, cx);
        let sections = [
            section(self.text(Text::Favorites), favorites, colors),
            section(self.text(Text::Pinned), pinned, colors),
        ];
        let separated = sections
            .into_iter()
            .flatten()
            .enumerate()
            .flat_map(|(index, section)| [(index > 0).then(|| divider(colors)), Some(section)])
            .flatten();
        self.subview(self.text(Text::Bookmarks), cx)
            .child(list("menu-bookmarks-list", separated))
            .child(divider(colors))
            .child(self.item(MANAGE_BOOKMARKS, cx))
    }

    fn folder_view(&self, id: FolderId, cx: &mut Context<Self>) -> Div {
        match self.current().folder(id) {
            Some(folder) => self.subview(folder.name.clone(), cx).child(list(
                "menu-folder-list",
                self.pinned_entries(&folder.items, cx),
            )),
            None => self.bookmarks_view(cx),
        }
    }

    fn layer_view(&self, layer: Option<Layer>, cx: &mut Context<Self>) -> Div {
        match layer {
            None => self.root_view(cx),
            Some(Layer::History) => self.history_view(cx),
            Some(Layer::ClosedTabs) => self.closed_tabs_view(cx),
            Some(Layer::Bookmarks) => self.bookmarks_view(cx),
            Some(Layer::Folder(id)) => self.folder_view(id, cx),
        }
    }

    pub(super) fn menu(&self, layers: &[Layer], cx: &mut Context<Self>) -> Stateful<Div> {
        self.layer_view(layers.last().copied(), cx)
            .id(("menu", layers.len()))
            .max_h_full()
            .overflow_y_scroll()
    }
}
