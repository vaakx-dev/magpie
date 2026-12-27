use super::{
    Dismiss,
    browser::Browser,
    icon::Icon,
    link_preview::{copy_url, identity},
    surface::{self, Colors, PANEL_CORNER_PX, text_button},
    toolbar::icon_button,
    window::{self, Shared},
};
use crate::{
    storage::{
        clock::Epoch,
        session::{Pane, SpaceId, Tab},
    },
    webview::{self, Browsing, Cutouts, Escape, Event, Opening, Runtime, Visibility, WebView},
};
use gpui::{
    App, Bounds, Context, Div, Entity, FocusHandle, Window, WindowBounds, WindowControlArea,
    WindowHandle, WindowOptions, div, prelude::*, px, rgba, size,
};
use url::Url;

pub(super) struct QuickWindow {
    main: WindowHandle<Browser>,
    view: Option<Entity<WebView>>,
    focus: FocusHandle,
    colors: Colors,
    cutouts: Cutouts,
    picking: bool,
}

pub(super) fn open(main: WindowHandle<Browser>, url: Url, cx: &mut App) -> gpui::Result<()> {
    let owner = main.entity(cx)?;
    let browser = owner.read(cx);
    let colors = *surface::colors(browser.scheme());
    let settings = browser.settings().clone();
    let setup = window::setup(Browsing::Quick, cx.global::<Shared>(), &settings);
    let opening = Opening {
        profile: Default::default(),
        url: Some(url),
        surfaces: browser.surfaces(),
        volume: Default::default(),
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(880.), px(660.)),
            cx,
        ))),
        window_min_size: Some(size(px(480.), px(280.))),
        titlebar: None,
        ..Default::default()
    };
    let mut result = Ok(());
    let handle = cx.open_window(options, |window, cx| {
        window.set_window_title("Quick Window");
        window.activate_window();
        cx.new(|cx: &mut Context<QuickWindow>| {
            let focus = cx.focus_handle();
            focus.focus(window);
            cx.observe_release_in(&owner, window, |_, _, window, _| window.remove_window())
                .detach();
            let view = match Runtime::new(window, setup, &settings) {
                Ok(runtime) => {
                    runtime.route_escape(Escape::Shell);
                    let view = cx.new(|cx| WebView::new(runtime, opening, cx));
                    cx.observe(&view, |_, _, cx| cx.notify()).detach();
                    cx.subscribe(&view, |quick, view, event: &Event, cx| match event {
                        Event::Link(url, ..) | Event::Opened(url, _) => {
                            view.update(cx, |view, cx| view.open(url.clone(), cx))
                        }
                        Event::Focused if quick.picking => {
                            quick.picking = false;
                            cx.notify();
                        }
                        _ => {}
                    })
                    .detach();
                    Some(view)
                }
                Err(error) => {
                    result = Err(error.into());
                    None
                }
            };
            QuickWindow {
                main,
                view,
                focus,
                colors,
                cutouts: Cutouts::default(),
                picking: false,
            }
        })
    })?;
    if result.is_err() {
        handle.update(cx, |_, window, _| window.remove_window())?;
    }
    result
}

impl QuickWindow {
    pub(super) fn promote(&mut self, space: SpaceId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.view.as_ref().map(|view| view.read(cx)) else {
            return;
        };
        let Some(url) = view.url().filter(|url| webview::web(url)) else {
            return;
        };
        let page = Pane {
            url: url.to_string(),
            title: view.title().to_string(),
        };
        let opened = self.main.update(cx, |browser, window, cx| {
            let now = Epoch::now();
            let tab = Tab::new(browser.store.next_tab_id(), page, now);
            let Some(destination) = browser.store.session.space_mut(space) else {
                return false;
            };
            destination.reopen(tab, now);
            browser.switch_space(space, cx);
            window.activate_window();
            true
        });
        if matches!(opened, Ok(true)) {
            window.remove_window();
        } else {
            cx.notify();
        }
    }

    fn picker(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.picking {
            return None;
        }
        let spaces = &self.main.read(cx).ok()?.store.session.spaces;
        let hover = self.colors.row_hover;
        let rows = spaces.iter().map(|space| {
            let id = space.id;
            div()
                .id(("space", id.0))
                .px_2()
                .py_1()
                .truncate()
                .cursor_pointer()
                .rounded_md()
                .hover(move |row| row.bg(rgba(hover)))
                .child(space.name.clone())
                .on_click(cx.listener(move |quick, _, window, cx| quick.promote(id, window, cx)))
        });
        let menu = surface::panel(&self.colors)
            .id("spaces")
            .max_h(px(220.))
            .overflow_y_scroll()
            .children(rows);
        Some(
            self.cutouts
                .see_through(PANEL_CORNER_PX)
                .absolute()
                .top_0()
                .right_2()
                .child(menu),
        )
    }
}

impl Render for QuickWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.cutouts.clear();
        let colors = &self.colors;
        let root = div()
            .key_context("Browser")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .text_sm()
            .text_color(rgba(colors.text))
            .bg(rgba(colors.surface))
            .on_action(cx.listener(|_, _: &Dismiss, window, _| window.remove_window()));
        let Some(view) = &self.view else { return root };
        let visibility = if self.picking {
            Visibility::Shown
        } else {
            Visibility::Focused
        };
        view.update(cx, |view, cx| view.show(visibility, cx));
        let Some(url) = view.read(cx).url().cloned() else {
            return root;
        };
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .p_2()
            .child(identity(&url, colors).window_control_area(WindowControlArea::Drag))
            .child(copy_url(&url, colors))
            .child(
                text_button("open-space", "Open in Space", colors)
                    .gap_1()
                    .child(Icon::ChevronDown.tinted(rgba(colors.text)))
                    .on_click(cx.listener(|quick, _, _, cx| {
                        quick.picking = !quick.picking;
                        cx.notify();
                    })),
            )
            .child(
                icon_button("close-quick", Icon::X, colors)
                    .on_click(|_, window, _| window.remove_window()),
            );
        root.child(self.cutouts.see_through(0.).flex_none().child(header))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(webview::surface(view.clone(), self.cutouts.clone(), 0.))
                    .children(self.picker(cx)),
            )
    }
}
