use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Div, ElementId, Entity, Focusable, Hsla,
    KeyBinding, MouseButton, ScrollWheelEvent, Stateful, Subscription, Transformation, Window,
    WindowControlArea, actions, div, percentage, prelude::*, px, rgba,
};

use super::{
    NewTab,
    browser::Browser,
    context_menu::Target,
    drag::Zones,
    favicon::site_icon,
    field::Field,
    frame::{self, Flow, INSET_PX},
    icon::Icon,
    session::pane_label,
    space::theme,
    surface::{CONTROL_CORNER_PX, Colors, ROW_HEIGHT_PX},
    tab::row_button,
    toolbar::{ADDRESS_HEIGHT_PX, BUTTON_PX, NAVIGATION_WIDTH_PX},
    top_bar::TOP_BAR_HEIGHT_PX,
};
use crate::{
    config::Switch,
    locale::Text,
    storage::{
        arrange::{Item, Spot},
        session::{Direction, Folder, FolderId, Pinned, Section, SpaceId, Tab, TabId},
    },
};

actions!(sidebar_rename, [CommitRename, CancelRename]);

const RENAME_CONTEXT: &str = "SidebarRename";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RenameTarget {
    Space(SpaceId),
    Folder(FolderId),
}

pub struct Rename {
    target: RenameTarget,
    field: Entity<Field>,
    _blur: Subscription,
}

pub fn bindings() -> Vec<KeyBinding> {
    let context = Some(RENAME_CONTEXT);
    vec![
        KeyBinding::new("enter", CommitRename, context),
        KeyBinding::new("escape", CancelRename, context),
    ]
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Roomy,
    Compact,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HeaderRows {
    One,
    Two,
}

const ROOMY_MIN_PX: f32 = 110.0;
const ONE_ROW_HEADER_CONTENT_PX: f32 = BUTTON_PX + NAVIGATION_WIDTH_PX + 3.0 * frame::GAP_PX;
const TWO_ROW_HEADER_CONTENT_PX: f32 = BUTTON_PX + 2.0 * frame::GAP_PX;
const NAVIGATION_ROW_PX: f32 = BUTTON_PX;
const TAB_TITLE_SEPARATOR: &str = "  ⫼  ";
const FOLDER_INDENT_PX: f32 = 14.0;
const CLOSE_ICON_PX: f32 = 14.0;
const CHEVRON_PX: f32 = 12.0;
const DIVIDER_PX: f32 = 9.0;
const CLEAR_DIVIDER_PX: f32 = 18.0;
const TAB_ROW_GROUP: &str = "tab-row";
const DIVIDER_GROUP: &str = "pinned-today-divider";
const SPINNER_CYCLE: Duration = Duration::from_millis(850);
const PROFILE_LABEL_MAX_PX: f32 = 72.0;
const PROFILE_LABEL_OPACITY: f32 = 0.7;

pub fn tab_title(tab: &Tab) -> String {
    if let Some(name) = tab.name() {
        return name.to_owned();
    }
    let titles: Vec<String> = tab.panes().iter().map(pane_label).collect();
    titles.join(TAB_TITLE_SEPARATOR)
}

fn loading_spinner(id: TabId, color: impl Into<Hsla>) -> AnyElement {
    Icon::LoaderCircle
        .tinted(color)
        .with_animation(
            ("tab-loading", id.0),
            Animation::new(SPINNER_CYCLE).repeat(),
            |icon, delta| icon.with_transformation(Transformation::rotate(percentage(delta))),
        )
        .into_any_element()
}

fn divider_space() -> Div {
    div()
        .h(px(DIVIDER_PX))
        .px_1()
        .flex()
        .items_center()
        .window_control_area(WindowControlArea::Drag)
}

fn separator(colors: &Colors) -> Div {
    divider_space().child(div().flex_1().h(px(1.0)).bg(rgba(colors.line)))
}

fn sidebar_row(row: Stateful<Div>) -> Stateful<Div> {
    row.h(px(ROW_HEIGHT_PX))
        .flex()
        .items_center()
        .rounded(px(CONTROL_CORNER_PX))
}

fn roomy_row(row: Stateful<Div>, depth: usize) -> Stateful<Div> {
    sidebar_row(row)
        .px_2()
        .ml(px(FOLDER_INDENT_PX * depth as f32))
        .gap_2()
}

fn compact_row(row: Stateful<Div>) -> Stateful<Div> {
    sidebar_row(row).justify_center()
}

fn square_button(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(BUTTON_PX))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(CONTROL_CORNER_PX))
}

const SWIPE_PX: f32 = 48.0;
const SWIPE_GAP: Duration = Duration::from_millis(160);
const SWIPE_COOLDOWN: Duration = Duration::from_millis(400);

#[derive(Default)]
pub(super) struct Swipe {
    distance: f32,
    last: Option<Instant>,
    switched: Option<Instant>,
}

impl Swipe {
    fn scroll(&mut self, x: f32, y: f32, now: Instant) -> Option<Direction> {
        let paused = self
            .last
            .replace(now)
            .is_some_and(|last| now.duration_since(last) > SWIPE_GAP);
        if paused || self.distance.signum() != x.signum() {
            self.distance = 0.0;
        }
        if x.abs() <= y.abs()
            || self
                .switched
                .is_some_and(|last| now.duration_since(last) < SWIPE_COOLDOWN)
        {
            self.distance = 0.0;
            return None;
        }
        self.distance += x;
        if self.distance.abs() < SWIPE_PX {
            return None;
        }
        self.distance = 0.0;
        self.switched = Some(now);
        Some(if x < 0.0 {
            Direction::Forward
        } else {
            Direction::Backward
        })
    }
}

impl Browser {
    fn header_fits(&self, content_px: f32) -> bool {
        let controls_px = frame::controls_width_px(self.layout().controls.style);
        self.sidebar_width_px() >= content_px + controls_px + 2.0 * INSET_PX
    }

    fn roomy_header_fits(&self) -> bool {
        match self.layout().top_bar {
            Switch::On => true,
            Switch::Off => self.header_fits(TWO_ROW_HEADER_CONTENT_PX),
        }
    }

    pub(super) fn density(&self) -> Density {
        match self.sidebar_width_px() >= ROOMY_MIN_PX && self.roomy_header_fits() {
            true => Density::Roomy,
            false => Density::Compact,
        }
    }

    fn header_rows(&self) -> HeaderRows {
        match self.header_fits(ONE_ROW_HEADER_CONTENT_PX) {
            true => HeaderRows::One,
            false => HeaderRows::Two,
        }
    }

    fn header_height_px(&self) -> f32 {
        match self.header_rows() {
            HeaderRows::One => TOP_BAR_HEIGHT_PX,
            HeaderRows::Two => TOP_BAR_HEIGHT_PX + frame::GAP_PX + NAVIGATION_ROW_PX,
        }
    }

    pub(super) fn chrome_height_px(&self) -> f32 {
        self.header_height_px() + frame::GAP_PX + ADDRESS_HEIGHT_PX
    }

    pub(super) fn tab_icon(&self, tab: &Tab, cx: &mut Context<Self>) -> AnyElement {
        let color = rgba(self.colors().muted);
        match self.tab_loading(tab.id, cx) {
            true => loading_spinner(tab.id, color),
            false => site_icon(&self.favicons, tab.url(), color, cx),
        }
    }

    fn tab_loading(&self, id: TabId, cx: &App) -> bool {
        self.live
            .get(&id)
            .is_some_and(|panes| panes.iter().any(|pane| pane.view.read(cx).loading()))
    }

    fn pinned_today_divider(&self, can_clear: bool, cx: &mut Context<Self>) -> Div {
        let colors = self.colors();
        let line = div()
            .flex_1()
            .h(px(1.0))
            .bg(rgba(colors.line))
            .window_control_area(WindowControlArea::Drag);
        if !can_clear {
            return separator(colors);
        }
        let (text, hover) = (colors.text, colors.row_hover);
        let clear = div()
            .id("clear-today")
            .px_1p5()
            .py_0p5()
            .rounded(px(CONTROL_CORNER_PX))
            .text_xs()
            .text_color(rgba(colors.muted))
            .cursor_pointer()
            .invisible()
            .group_hover(DIVIDER_GROUP, |button| button.visible())
            .hover(move |button| button.text_color(rgba(text)).bg(rgba(hover)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|browser, _, _, cx| browser.clear_today(cx)))
            .child(self.text(Text::Clear));
        div()
            .h(px(CLEAR_DIVIDER_PX))
            .px_1()
            .flex()
            .items_center()
            .gap_1()
            .group(DIVIDER_GROUP)
            .child(line)
            .child(clear)
    }

    fn pinned_end(&self, cx: &mut Context<Self>) -> Option<Div> {
        let space = self.current();
        let has_pinned = !space.pinned.is_empty();
        let can_clear = !space.today.is_empty() && self.density() == Density::Roomy;
        match (has_pinned, can_clear, cx.has_active_drag()) {
            (false, _, true) => Some(self.drop_zone(
                divider_space(),
                Zones::whole(Spot::Top(Section::Pinned)),
                cx,
            )),
            (true, _, _) | (false, true, false) => Some(self.pinned_today_divider(can_clear, cx)),
            (false, false, false) => None,
        }
    }

    fn row(&self, tab: &Tab, depth: usize, cx: &mut Context<Self>) -> AnyElement {
        let id = tab.id;
        let active = self.current().active == Some(id);
        let title = tab_title(tab);
        let returning = tab.return_url().is_some();
        let action = if returning { Icon::Home } else { Icon::X };
        let colors = self.colors();
        let favicon = self.tab_icon(tab, cx);
        let (row_active, row_hover) = (colors.row_active, colors.row_hover);
        let zones = Zones {
            upper: Spot::Before(Item::Tab(id)),
            lower: Spot::After(Item::Tab(id)),
        };
        let slot = self.tab_slot(div().id(("tab", id.0)), id, cx);
        let row = self
            .drop_zone(
                self.draggable_item(slot, Item::Tab(id), title.clone(), cx),
                zones,
                cx,
            )
            .group(TAB_ROW_GROUP)
            .when(active, |row| row.bg(rgba(row_active)))
            .when(!active, |row| row.hover(|row| row.bg(rgba(row_hover))))
            .on_click(cx.listener(move |browser, _, _, cx| browser.activate(id, cx)))
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(Target::Tab(id), cx),
            );
        let row = self.peekable(row, id, cx);
        let lock = tab
            .keep_loaded
            .then(|| Icon::Lock.tinted(rgba(colors.muted)).size(px(11.0)));
        let row = match self.density() {
            Density::Compact => compact_row(row)
                .relative()
                .child(favicon)
                .children(lock.map(|icon| div().absolute().right_0().bottom_0().child(icon))),
            Density::Roomy => roomy_row(row, depth)
                .child(favicon)
                .child(div().flex_1().min_w_0().truncate().child(title))
                .children(lock)
                .children(self.sound_badge(id, cx))
                .child(
                    row_button(
                        ("close", id.0),
                        action.tinted(rgba(colors.muted)).size(px(CLOSE_ICON_PX)),
                        colors,
                    )
                    .when(!active && !returning, |button| {
                        button
                            .invisible()
                            .group_hover(TAB_ROW_GROUP, |button| button.visible())
                    })
                    .on_click(cx.listener(move |browser, _, _, cx| {
                        cx.stop_propagation();
                        browser.close(id, cx);
                    })),
                ),
        };
        row.into_any_element()
    }

    pub(super) fn start_rename(
        &mut self,
        target: RenameTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let initial = match target {
            RenameTarget::Space(id) => {
                self.switch_space(id, cx);
                self.store
                    .session
                    .space(id)
                    .map(|space| space.name.clone())
                    .unwrap_or_default()
            }
            RenameTarget::Folder(id) => self
                .current()
                .folder(id)
                .map(|folder| folder.name.clone())
                .unwrap_or_default(),
        };
        let field = cx.new(|cx| Field::new("Name", &initial, cx).with_all_selected());
        let focus = field.focus_handle(cx);
        let blur = cx.on_blur(&focus, window, |browser, _, cx| {
            browser.sidebar_rename = None;
            cx.notify();
        });
        focus.focus(window);
        self.sidebar_rename = Some(Rename {
            target,
            field,
            _blur: blur,
        });
        cx.notify();
    }

    fn commit_rename(&mut self, _: &CommitRename, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rename) = self.sidebar_rename.take() else {
            return;
        };
        let text = rename.field.read(cx).text().to_owned();
        self.focus.focus(window);
        match rename.target {
            RenameTarget::Space(id) => self.rename_space(id, &text, cx),
            RenameTarget::Folder(id) => self.rename_folder(id, &text, cx),
        }
    }

    fn cancel_rename(&mut self, _: &CancelRename, window: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_rename = None;
        self.focus.focus(window);
        cx.notify();
    }

    fn rename_input(&self, field: &Entity<Field>, cx: &mut Context<Self>) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .px_1()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(self.colors().surface))
            .key_context(RENAME_CONTEXT)
            .on_action(cx.listener(Self::commit_rename))
            .on_action(cx.listener(Self::cancel_rename))
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
            })
            .child(field.clone())
    }

    fn folder_row(&self, folder: &Folder, depth: usize, cx: &mut Context<Self>) -> AnyElement {
        let id = folder.id;
        let (chevron, icon) = match folder.collapsed {
            true => (Icon::ChevronRight, Icon::Folder),
            false => (Icon::ChevronDown, Icon::FolderOpen),
        };
        let colors = self.colors();
        let (row_hover, muted) = (colors.row_hover, rgba(colors.muted));
        let zones = Zones {
            upper: Spot::Before(Item::Folder(id)),
            lower: Spot::Into(id),
        };
        let renaming = self
            .sidebar_rename
            .as_ref()
            .filter(|rename| rename.target == RenameTarget::Folder(id));
        let row = self.draggable_item(
            div().id(("folder", id.0)),
            Item::Folder(id),
            folder.name.clone(),
            cx,
        );
        let row = self
            .drop_zone(row, zones, cx)
            .hover(move |row| row.bg(rgba(row_hover)))
            .on_click(cx.listener(move |browser, _, _, cx| browser.toggle_folder(id, cx)))
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(Target::Folder(id), cx),
            );
        let row = match self.density() {
            Density::Compact => compact_row(row).child(icon.tinted(muted)),
            Density::Roomy => roomy_row(row, depth)
                .child(chevron.tinted(muted).size(px(CHEVRON_PX)))
                .child(icon.tinted(muted))
                .child(match renaming {
                    Some(rename) => self.rename_input(&rename.field, cx),
                    None => div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(folder.name.clone()),
                }),
        };
        row.into_any_element()
    }

    fn pinned_rows(
        &self,
        items: &[Pinned],
        depth: usize,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        items
            .iter()
            .flat_map(|item| match item {
                Pinned::Tab(tab) => vec![self.row(tab, depth, cx)],
                Pinned::Folder(folder) => {
                    let mut rows = vec![self.folder_row(folder, depth, cx)];
                    if !folder.collapsed {
                        rows.extend(self.pinned_rows(&folder.items, depth + 1, cx));
                    }
                    rows
                }
            })
            .collect()
    }

    fn new_tab_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors();
        let (row_hover, muted) = (colors.row_hover, rgba(colors.muted));
        let row = self.drop_zone(
            div().id("new-tab"),
            Zones::whole(Spot::Top(Section::Today)),
            cx,
        );
        let row = row
            .text_color(muted)
            .hover(move |row| row.bg(rgba(row_hover)))
            .on_click(cx.listener(|_, _, window, cx| window.dispatch_action(Box::new(NewTab), cx)));
        let plus = Icon::Plus.tinted(muted);
        match self.density() {
            Density::Compact => compact_row(row).child(plus),
            Density::Roomy => roomy_row(row, 0).child(plus).child(self.text(Text::NewTab)),
        }
    }

    fn space_buttons(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let current = self.current().id;
        let colors = self.colors();
        let (row_active, row_hover) = (colors.row_active, colors.row_hover);
        let (text, muted) = (rgba(colors.text), rgba(colors.muted));
        self.store
            .session
            .spaces
            .iter()
            .map(|space| {
                let id = space.id;
                let active = id == current;
                let icon_color = match active {
                    true => text,
                    false => muted,
                };
                self.space_drop_zone(square_button(("space", id.0)), id, cx)
                    .when(active, |button| button.bg(rgba(row_active)).shadow_sm())
                    .when(!active, |button| {
                        button.hover(|button| button.bg(rgba(row_hover)))
                    })
                    .on_click(cx.listener(move |browser, _, _, cx| browser.switch_space(id, cx)))
                    .on_mouse_down(
                        MouseButton::Right,
                        self.context_menu_opener(Target::Space(id), cx),
                    )
                    .child(theme(space).icon.tinted(icon_color))
                    .into_any_element()
            })
            .collect()
    }

    fn profile_label(&self) -> Option<Div> {
        let profiles = self.store.profiles();
        let name = profiles.custom_name(&self.current().profile)?;
        Some(
            div()
                .flex_none()
                .max_w(px(PROFILE_LABEL_MAX_PX))
                .truncate()
                .font_weight(gpui::FontWeight::NORMAL)
                .opacity(PROFILE_LABEL_OPACITY)
                .child(name.to_owned()),
        )
    }

    fn space_name(&self, cx: &mut Context<Self>) -> Div {
        let id = self.current().id;
        if let Some(rename) = self
            .sidebar_rename
            .as_ref()
            .filter(|rename| rename.target == RenameTarget::Space(id))
        {
            return self.rename_input(&rename.field, cx);
        }
        frame::drag()
            .min_w_0()
            .flex()
            .items_center()
            .gap_1()
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(rgba(self.colors().muted))
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(Target::Space(id), cx),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(self.current().name.clone()),
            )
            .children(self.profile_label())
    }

    fn spaces_switcher(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let switcher = div().flex().gap_1().pt_2();
        let switcher = match self.density() {
            Density::Compact => switcher.flex_col().items_center(),
            Density::Roomy => switcher.child(self.space_name(cx)),
        };
        switcher.children(self.space_buttons(cx))
    }

    fn header_bar(&self, content: Vec<AnyElement>, window: &Window) -> AnyElement {
        let controls = self.layout().controls;
        let strip = frame::controls(controls, Flow::Row, self.colors(), window);
        frame::bar(controls.side, strip, content)
            .h(px(TOP_BAR_HEIGHT_PX))
            .into_any_element()
    }

    fn navigation_row(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .h(px(NAVIGATION_ROW_PX))
            .flex()
            .items_center()
            .gap(px(frame::GAP_PX))
            .child(self.navigation(cx))
            .child(frame::drag())
            .into_any_element()
    }

    fn header(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let toggle = self.sidebar_button(cx).into_any_element();
        let drag = frame::drag().into_any_element();
        match self.header_rows() {
            HeaderRows::One => {
                let navigation = self.navigation(cx).into_any_element();
                vec![self.header_bar(vec![toggle, navigation, drag], window)]
            }
            HeaderRows::Two => vec![
                self.header_bar(vec![toggle, drag], window),
                self.navigation_row(cx),
            ],
        }
    }

    fn address_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(frame::GAP_PX))
            .child(self.address_bar(cx).flex_1().min_w_0())
            .child(self.menu_button(cx))
    }

    fn compact_header(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let controls = frame::controls(self.layout().controls, Flow::Column, self.colors(), window);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .child(controls)
            .child(self.sidebar_button(cx))
            .child(self.menu_button(cx))
    }

    fn chrome(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match self.density() {
            Density::Compact => vec![self.compact_header(window, cx).into_any_element()],
            Density::Roomy => {
                let mut chrome = self.header(window, cx);
                chrome.push(self.address_row(cx).into_any_element());
                chrome
            }
        }
    }

    fn player(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match self.density() {
            Density::Compact => self.mini_player_button(cx).map(|button| {
                div()
                    .flex()
                    .justify_center()
                    .child(button)
                    .into_any_element()
            }),
            Density::Roomy => self.mini_player(cx),
        }
    }

    fn badge(&self) -> Option<AnyElement> {
        let badge = self.private_badge()?;
        let roomy = self.density() == Density::Roomy;
        roomy.then(|| div().flex().px_1().child(badge).into_any_element())
    }

    pub(super) fn sidebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::config::desktop::Block;
        let chrome = !self.layout().top_bar.on();
        let mut blocks = Vec::new();
        for (block, hidden) in self.desktop().blocks.entries() {
            if hidden {
                continue;
            }
            let space = self.current();
            match block {
                Block::Favorites => blocks.push(self.favorites_grid(cx).into_any_element()),
                Block::Pinned => {
                    blocks.extend(self.pinned_rows(&space.pinned, 0, cx));
                    blocks.extend(self.pinned_end(cx).map(IntoElement::into_any_element));
                }
                Block::Today => {
                    blocks.push(self.new_tab_row(cx).into_any_element());
                    blocks.extend(space.today.iter().map(|tab| self.row(tab, 0, cx)));
                    blocks.push(frame::drag().into_any_element());
                }
                Block::Player => blocks.extend(self.player(cx)),
                Block::Library => blocks.push(self.library_button(cx).into_any_element()),
            }
        }
        div()
            .id("sidebar")
            .on_scroll_wheel(
                cx.listener(|browser, event: &ScrollWheelEvent, window, cx| {
                    if cx.has_active_drag() || event.modifiers.control || event.modifiers.alt {
                        return;
                    }
                    let delta = event.delta.pixel_delta(window.line_height());
                    if let Some(direction) =
                        browser
                            .swipe
                            .scroll(delta.x.into(), delta.y.into(), Instant::now())
                    {
                        if let Some(id) = browser.store.session.adjacent_space(direction) {
                            browser.switch_space(id, cx);
                        }
                        cx.stop_propagation();
                    }
                }),
            )
            .on_hover(cx.listener(|browser, hovered: &bool, _, cx| {
                if !hovered {
                    browser.stop_peeking(cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(Target::Sidebar, cx),
            )
            .w(px(self.sidebar_width_px()))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .px(px(INSET_PX))
            .pb(px(INSET_PX))
            .when(!chrome, |sidebar| sidebar.pt(px(INSET_PX)))
            .gap(px(frame::GAP_PX))
            .when(chrome, |sidebar| {
                sidebar
                    .children(self.chrome(window, cx))
                    .children(self.quick_actions(cx))
            })
            .children(self.badge())
            .child(
                div()
                    .id("tabs")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .children(blocks),
            )
            .child(self.spaces_switcher(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swipe_accumulates_one_direction_and_rejects_inertia() {
        let mut swipe = Swipe::default();
        let start = Instant::now();
        let mut scroll = |x, y, ms| swipe.scroll(x, y, start + Duration::from_millis(ms));
        assert_eq!(scroll(47., 0., 0), None);
        assert_eq!(scroll(-24., 1., 20), None);
        assert_eq!(scroll(-24., 0., 40), Some(Direction::Forward));
        assert_eq!(scroll(90., 0., 439), None);
        assert_eq!(scroll(48., 0., 440), Some(Direction::Backward));
    }

    #[test]
    fn swipe_ignores_vertical_scroll_and_forgets_interrupted_gestures() {
        let mut swipe = Swipe::default();
        let start = Instant::now();
        assert_eq!(swipe.scroll(40., 0., start), None);
        assert_eq!(swipe.scroll(100., 101., start), None);
        assert_eq!(swipe.scroll(40., 0., start), None);
        assert_eq!(swipe.scroll(40., 0., start + Duration::from_secs(1)), None);
    }
}
