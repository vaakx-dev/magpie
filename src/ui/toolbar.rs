use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    AnyElement, Bounds, ClickEvent, Context, CursorStyle, Div, ElementId, Entity, Focusable, Hsla,
    KeyBinding, MouseButton, Pixels, Stateful, Subscription, Window, actions, anchored, canvas,
    div, point, prelude::*, px, rgba, transparent_black,
};
use url::Url;

use super::{
    Back, Forward, Reload, ToggleSidebar,
    browser::{Browser, Popover},
    command::{Mode, Target},
    context_menu::{Menu, Target as MenuTarget},
    favicon::site_icon,
    field::{Changed, Field},
    icon::Icon,
    sidebar::Density,
    surface::{CONTROL_CORNER_PX, Colors, PANEL_CORNER_PX, panel, tint},
};
use crate::{
    address::{destination, display, keyword_search},
    autocomplete,
    config::{Side, Sidebar},
    locale::Text,
    storage::{
        search::Source,
        session::{Direction, TabId},
    },
};

actions!(
    address_bar,
    [Navigate, CancelEdit, SelectPrevious, SelectNext]
);

const MAX_SUGGESTIONS: usize = 7;
const DROPDOWN_GAP_PX: f32 = 4.0;
const DROPDOWN_MIN_WIDTH_PX: f32 = 280.0;
const DROPDOWN_ROW_HEIGHT_PX: f32 = 30.0;

#[derive(Clone)]
enum SuggestionKind {
    Keyword(Url),
    OpenTab(TabId),
    Page(Url),
}

#[derive(Clone)]
struct Suggestion {
    title: String,
    detail: String,
    url: String,
    kind: SuggestionKind,
}

pub struct Edit {
    field: Entity<Field>,
    suggestions: Vec<Suggestion>,
    selected: Option<usize>,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    _changed: Subscription,
    _blur: Subscription,
}

pub const BUTTON_PX: f32 = 28.0;
const NAVIGATION_GAP_PX: f32 = 4.0;
const NAVIGATION_BUTTONS: f32 = 3.0;
pub const NAVIGATION_WIDTH_PX: f32 =
    NAVIGATION_BUTTONS * BUTTON_PX + (NAVIGATION_BUTTONS - 1.0) * NAVIGATION_GAP_PX;
pub const ADDRESS_HEIGHT_PX: f32 = 30.0;
const INNER_BUTTON_PX: f32 = 24.0;
const INNER_BUTTON_INSET_PX: f32 = (ADDRESS_HEIGHT_PX - INNER_BUTTON_PX) / 2.0;
const CONTEXT: &str = "AddressBar";
const EDIT_RING_ALPHA: u8 = 0xcc;

pub fn bindings() -> Vec<KeyBinding> {
    let context = Some(CONTEXT);
    vec![
        KeyBinding::new("enter", Navigate, context),
        KeyBinding::new("escape", CancelEdit, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
    ]
}

fn plain_button(id: impl Into<ElementId>, icon: Icon, color: Hsla) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(BUTTON_PX))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(CONTROL_CORNER_PX))
        .child(icon.tinted(color))
}

pub fn icon_button(id: impl Into<ElementId>, icon: Icon, colors: &Colors) -> Stateful<Div> {
    let hover = colors.overlay;
    plain_button(id, icon, rgba(colors.text).into()).hover(move |button| button.bg(rgba(hover)))
}

fn nav_button(id: &'static str, icon: Icon, enabled: bool, colors: &Colors) -> Stateful<Div> {
    match enabled {
        true => icon_button(id, icon, colors),
        false => plain_button(id, icon, rgba(colors.faint).into()),
    }
}

impl Browser {
    fn hold_history(
        &mut self,
        target: MenuTarget,
        position: gpui::Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let pane = self.active_view().cloned();
        self.history_hold = Some(cx.spawn(async move |browser, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(450))
                .await;
            browser
                .update(cx, |browser, cx| {
                    if browser.active_view() != pane.as_ref() || browser.popover.is_some() {
                        return;
                    }
                    browser.popover = Some(Popover::Context(Menu::new(target, position)));
                    cx.notify();
                })
                .ok();
        }));
    }

    fn history_button(
        &self,
        direction: Direction,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (id, icon) = match direction {
            Direction::Backward => ("back", Icon::ArrowLeft),
            Direction::Forward => ("forward", Icon::ArrowRight),
        };
        let target = MenuTarget::History(direction);
        let button = nav_button(id, icon, enabled, self.colors());
        if !enabled {
            return button;
        }
        let has_entries = self
            .active_view()
            .is_some_and(|view| view.read(cx).history_targets(direction).next().is_some());
        button
            .when(has_entries, |button| {
                button
                    .on_mouse_down(MouseButton::Right, self.context_menu_opener(target, cx))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |browser, event: &gpui::MouseDownEvent, _, cx| {
                            browser.hold_history(target, event.position, cx);
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|browser, _, _, _| browser.history_hold = None),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|browser, _, _, _| browser.history_hold = None),
                    )
                    .on_hover(cx.listener(|browser, hovered: &bool, _, _| {
                        if !hovered {
                            browser.history_hold = None;
                        }
                    }))
            })
            .on_click(cx.listener(move |browser, _, window, cx| {
                if browser.popover.is_some() {
                    return;
                }
                match direction {
                    Direction::Backward => browser.back(&Back, window, cx),
                    Direction::Forward => browser.forward(&Forward, window, cx),
                }
            }))
    }

    pub(super) fn navigation(&self, cx: &mut Context<Self>) -> Div {
        let view = self.active_view().map(|view| view.read(cx));
        let back = view.is_some_and(|view| view.can_go_back());
        let forward = view.is_some_and(|view| view.can_go_forward());
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(NAVIGATION_GAP_PX))
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(MenuTarget::Navigation, cx),
            )
            .child(self.history_button(Direction::Backward, back, cx))
            .child(self.history_button(Direction::Forward, forward, cx))
            .child(self.reload_button(cx))
    }

    pub(super) fn sidebar_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let icon = match self.layout().sidebar_side {
            Side::Left => Icon::PanelLeft,
            Side::Right => Icon::PanelRight,
        };
        icon_button("toggle-sidebar", icon, self.colors()).on_click(
            cx.listener(|browser, _, window, cx| {
                browser.toggle_sidebar(&ToggleSidebar, window, cx)
            }),
        )
    }

    fn reload_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let view = self.active_view().map(|view| view.read(cx));
        let loading = view.is_some_and(|view| view.loading());
        let reloadable = view.is_some_and(|view| view.url().is_some());
        let (id, icon) = match loading {
            true => ("stop", Icon::X),
            false => ("reload", Icon::RotateCw),
        };
        let press = cx.listener(move |browser, _: &ClickEvent, window, cx| match loading {
            true => browser.stop(cx),
            false => browser.reload(&Reload, window, cx),
        });
        nav_button(id, icon, reloadable, self.colors())
            .when(reloadable, |button| button.on_click(press))
    }

    fn favorited(&self) -> bool {
        let space = self.current();
        space.active_tab().is_some_and(|tab| {
            let url = &tab.focused().url;
            space.favorites.iter().any(|link| &link.url == url)
        })
    }

    fn favorite_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let open = self.current().active_tab().is_some();
        let star: Hsla = match (open, self.favorited()) {
            (false, _) => rgba(colors.faint).into(),
            (true, true) => rgba(colors.text).into(),
            (true, false) => rgba(colors.muted).into(),
        };
        let cursor = match open {
            true => CursorStyle::PointingHand,
            false => CursorStyle::Arrow,
        };
        let hover = colors.overlay;
        plain_button("favorite-page", Icon::Star, star)
            .size(px(INNER_BUTTON_PX))
            .cursor(cursor)
            .when(open, |button| {
                button.hover(move |button| button.bg(rgba(hover)))
            })
            .on_click(cx.listener(|browser, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                browser.toggle_favorite(cx);
            }))
    }

    fn address_bar_shown(&self) -> bool {
        let layout = self.layout();
        let roomy_sidebar = layout.sidebar == Sidebar::Shown && self.density() == Density::Roomy;
        layout.top_bar.on() || roomy_sidebar
    }

    pub(super) fn current_address(&self, cx: &Context<Self>) -> String {
        self.active_view()
            .and_then(|view| view.read(cx).url().map(Url::to_string))
            .unwrap_or_default()
    }

    pub(super) fn edit_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = self.current_address(cx);
        match self.address_bar_shown() {
            true => self.start_editing_address(&address, window, cx),
            false => self.show_palette(Mode::Everything(Target::Current), address, window, cx),
        }
    }

    fn start_editing_address(
        &mut self,
        address: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let placeholder = self.text(Text::SearchOrEnterAddress);
        let field = cx.new(|cx| Field::new(placeholder, address, cx));
        let focus = field.focus_handle(cx);
        let changed = cx.subscribe(&field, |browser, _, _: &Changed, cx| {
            browser.refresh_address_suggestions(cx);
        });
        let blur = cx.on_blur(&focus, window, |browser, _, cx| {
            browser.stop_editing_address(cx)
        });
        focus.focus(window);
        let suggestions = self.address_suggestions(address);
        self.address_edit = Some(Edit {
            field,
            suggestions,
            selected: None,
            bounds: Rc::new(Cell::new(None)),
            _changed: changed,
            _blur: blur,
        });
        cx.notify();
    }

    fn address_suggestions(&self, raw: &str) -> Vec<Suggestion> {
        let query = raw.trim();
        if query.is_empty() {
            return Vec::new();
        }
        let mut items = Vec::new();
        if let Some(hit) = keyword_search(query) {
            let title = match hit.query.is_empty() {
                true => format!("Open {}", hit.name),
                false => format!("Search {} for \"{}\"", hit.name, hit.query),
            };
            let url = hit.url.to_string();
            items.push(Suggestion {
                title,
                detail: format!("@{}", hit.tag),
                url,
                kind: SuggestionKind::Keyword(hit.url),
            });
        }
        let results = self.results(query);
        for result in &results {
            if items.len() >= MAX_SUGGESTIONS {
                break;
            }
            let kind = match (result.source, result.tab) {
                (Source::OpenTab, Some(id)) => SuggestionKind::OpenTab(id),
                _ => match Url::parse(&result.url) {
                    Ok(url) => SuggestionKind::Page(url),
                    Err(_) => continue,
                },
            };
            let detail = match result.source {
                Source::OpenTab => "Switch to tab".to_owned(),
                Source::Pinned | Source::Favorite => format!("Bookmark · {}", display(&result.url)),
                Source::History | Source::Archived => display(&result.url),
            };
            let title = match result.title.is_empty() {
                true => display(&result.url),
                false => result.title.clone(),
            };
            items.push(Suggestion {
                title,
                detail,
                url: result.url.clone(),
                kind,
            });
        }
        if items.len() < MAX_SUGGESTIONS {
            let known: Vec<&str> = results.iter().map(|result| result.url.as_str()).collect();
            for url in autocomplete::suggestions(query, known) {
                if items.len() >= MAX_SUGGESTIONS {
                    break;
                }
                let shown = display(url.as_str());
                items.push(Suggestion {
                    title: shown.clone(),
                    detail: shown,
                    url: url.to_string(),
                    kind: SuggestionKind::Page(url),
                });
            }
        }
        items
    }

    fn refresh_address_suggestions(&mut self, cx: &mut Context<Self>) {
        let Some(query) = self
            .address_edit
            .as_ref()
            .map(|edit| edit.field.read(cx).text().to_owned())
        else {
            return;
        };
        let suggestions = self.address_suggestions(&query);
        if let Some(edit) = &mut self.address_edit {
            edit.suggestions = suggestions;
            edit.selected = None;
        }
        cx.notify();
    }

    fn select_previous_suggestion(
        &mut self,
        _: &SelectPrevious,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = &mut self.address_edit else {
            return;
        };
        if edit.suggestions.is_empty() {
            return;
        }
        edit.selected = match edit.selected {
            None => Some(edit.suggestions.len() - 1),
            Some(0) => None,
            Some(index) => Some(index - 1),
        };
        cx.notify();
    }

    fn select_next_suggestion(&mut self, _: &SelectNext, _: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = &mut self.address_edit else {
            return;
        };
        if edit.suggestions.is_empty() {
            return;
        }
        edit.selected = match edit.selected {
            None => Some(0),
            Some(index) if index + 1 < edit.suggestions.len() => Some(index + 1),
            Some(_) => None,
        };
        cx.notify();
    }

    fn pick_suggestion(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.address_edit.take() else {
            return;
        };
        self.focus.focus(window);
        cx.notify();
        let Some(suggestion) = edit.suggestions.into_iter().nth(index) else {
            return;
        };
        match suggestion.kind {
            SuggestionKind::OpenTab(id) => self.activate(id, cx),
            SuggestionKind::Keyword(url) | SuggestionKind::Page(url) => {
                self.open(url, Target::Current, cx)
            }
        }
    }

    pub(super) fn address_field(&self) -> Option<&Entity<Field>> {
        self.address_edit.as_ref().map(|edit| &edit.field)
    }

    pub(super) fn paste_and_go(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        self.address_edit = None;
        self.focus.focus(window);
        let url = destination(trimmed, &self.settings().general.search).url();
        self.open(url, Target::Current, cx);
    }

    pub(super) fn stop_editing_address(&mut self, cx: &mut Context<Self>) {
        self.address_edit = None;
        cx.notify();
    }

    fn navigate(&mut self, _: &Navigate, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(selected) = self.address_edit.as_ref().and_then(|edit| edit.selected) {
            self.pick_suggestion(selected, window, cx);
            return;
        }
        let Some(edit) = self.address_edit.take() else {
            return;
        };
        let typed = edit.field.read(cx).text().trim().to_owned();
        self.focus.focus(window);
        cx.notify();
        if typed.is_empty() {
            return;
        }
        let url = destination(&typed, &self.settings().general.search).url();
        self.open(url, Target::Current, cx);
    }

    fn cancel_edit(&mut self, _: &CancelEdit, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_editing_address(cx);
        self.focus.focus(window);
    }

    fn address_editor(
        &self,
        bar: Stateful<Div>,
        edit: &Edit,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let bounds_slot = Rc::clone(&edit.bounds);
        let measure = canvas(
            move |bounds, _, _| bounds_slot.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        bar.relative()
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::navigate))
            .on_action(cx.listener(Self::cancel_edit))
            .on_action(cx.listener(Self::select_previous_suggestion))
            .on_action(cx.listener(Self::select_next_suggestion))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .border_color(tint(self.colors().muted, EDIT_RING_ALPHA))
            .child(measure)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(edit.field.clone()),
            )
    }

    pub(super) fn address_suggestions_overlay(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let edit = self.address_edit.as_ref()?;
        if edit.suggestions.is_empty() {
            return None;
        }
        let bounds = edit.bounds.get()?;
        let colors = self.colors();
        let width_px = f32::from(bounds.size.width).max(DROPDOWN_MIN_WIDTH_PX);
        let origin = point(bounds.origin.x, bounds.bottom() + px(DROPDOWN_GAP_PX));
        let rows: Vec<Stateful<Div>> = edit
            .suggestions
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = edit.selected == Some(index);
                let hover = colors.overlay;
                let active = colors.row_active;
                let icon = match item.kind {
                    SuggestionKind::Keyword(_) => {
                        Icon::Search.tinted(rgba(colors.muted)).into_any_element()
                    }
                    SuggestionKind::OpenTab(_) | SuggestionKind::Page(_) => {
                        site_icon(&self.favicons, &item.url, rgba(colors.muted), cx)
                    }
                };
                div()
                    .id(("address-suggestion", index))
                    .h(px(DROPDOWN_ROW_HEIGHT_PX))
                    .px_2()
                    .rounded(px(CONTROL_CORNER_PX))
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .when(selected, |row| row.bg(rgba(active)))
                    .when(!selected, |row| row.hover(move |row| row.bg(rgba(hover))))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |browser, _, window, cx| {
                            cx.stop_propagation();
                            browser.pick_suggestion(index, window, cx);
                        }),
                    )
                    .child(icon)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(rgba(colors.text))
                            .child(item.title.clone()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .max_w(px(width_px * 0.45))
                            .truncate()
                            .text_xs()
                            .text_color(rgba(colors.muted))
                            .child(item.detail.clone()),
                    )
            })
            .collect();
        let card = panel(colors)
            .w(px(width_px))
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .children(rows);
        Some(
            anchored()
                .position(origin)
                .snap_to_window_with_margin(px(8.0))
                .child(self.cutouts.see_through(PANEL_CORNER_PX).child(card))
                .into_any_element(),
        )
    }

    fn address_display(&self, bar: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let url = self
            .active_view()
            .and_then(|view| view.read(cx).url().cloned());
        let address = url.as_ref().map_or_else(
            || self.text(Text::SearchOrEnterAddress).to_owned(),
            |url| display(url.as_str()),
        );
        let colors = self.colors();
        let hover = colors.surface_hover;
        bar.hover(move |bar| bar.bg(rgba(hover)))
            .cursor_text()
            .on_click(
                cx.listener(|browser, _: &ClickEvent, window, cx| browser.edit_address(window, cx)),
            )
            .children(self.site_badge(url.as_ref(), cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgba(colors.text))
                    .child(address),
            )
            .children(self.zoom_badge(cx))
            .child(self.favorite_button(cx))
    }

    pub(super) fn address_bar(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let bar = div()
            .id("address-bar")
            .h(px(ADDRESS_HEIGHT_PX))
            .pl_2()
            .pr(px(INNER_BUTTON_INSET_PX))
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(CONTROL_CORNER_PX))
            .border_1()
            .border_color(transparent_black())
            .bg(rgba(self.colors().surface))
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(MenuTarget::AddressBar, cx),
            );
        match &self.address_edit {
            Some(edit) => self.address_editor(bar, edit, cx),
            None => self.address_display(bar, cx),
        }
    }
}
