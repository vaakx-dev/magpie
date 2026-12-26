use gpui::{Context, Div, div, prelude::*, px, rgba};

use super::{browser::Browser, frame, icon::Icon};

use crate::storage::session::{Link, Session, Space, SpaceId, SpaceTheme};

pub struct Theme {
    pub name: &'static str,
    pub icon: Icon,
}

pub const THEMES: [Theme; 6] = [
    Theme {
        name: "Personal",
        icon: Icon::Sparkle,
    },
    Theme {
        name: "Work",
        icon: Icon::Briefcase,
    },
    Theme {
        name: "Reading",
        icon: Icon::BookOpen,
    },
    Theme {
        name: "Studio",
        icon: Icon::Palette,
    },
    Theme {
        name: "Lab",
        icon: Icon::Flask,
    },
    Theme {
        name: "Desk",
        icon: Icon::Coffee,
    },
];

const SEEDED_SPACES: usize = 3;

const FAVORITES: [(&str, &str); 2] = [
    ("YouTube", "https://www.youtube.com/"),
    ("Magpie", "https://github.com/vaakx-dev/magpie"),
];

pub fn theme(space: &Space) -> &'static Theme {
    THEMES
        .iter()
        .find(|theme| theme.name == space.theme)
        .unwrap_or(&THEMES[0])
}

pub fn space(id: SpaceId, theme: &Theme) -> Space {
    Space::new(id, theme.name, theme.name)
}

fn default_favorites() -> Vec<Link> {
    FAVORITES
        .iter()
        .map(|(title, url)| Link {
            url: (*url).to_owned(),
            title: (*title).to_owned(),
        })
        .collect()
}

fn seed(session: &mut Session) {
    session.spaces = THEMES
        .iter()
        .take(SEEDED_SPACES)
        .zip(1..)
        .map(|(theme, id)| Space {
            favorites: default_favorites(),
            ..space(SpaceId(id), theme)
        })
        .collect();
}

pub fn prepare(session: &mut Session) {
    if session.spaces.is_empty() {
        seed(session);
    }
    if session.active_space().is_none() {
        session.active = session.spaces.first().map(|space| space.id);
    }
    for space in &mut session.spaces {
        if space.active_tab().is_none() {
            space.active = space.today.first().map(|tab| tab.id);
        }
    }
}

const SWATCHES: [SpaceTheme; 7] = [
    SpaceTheme::Monochrome,
    SpaceTheme::Solid([58, 136, 237]),
    SpaceTheme::Solid([34, 172, 124]),
    SpaceTheme::Solid([225, 119, 67]),
    SpaceTheme::Gradient([51, 99, 243], [46, 199, 163]),
    SpaceTheme::Gradient([142, 87, 242], [229, 92, 149]),
    SpaceTheme::Gradient([241, 97, 99], [246, 183, 69]),
];

fn swatch(theme: SpaceTheme) -> gpui::Background {
    let opaque = |[r, g, b]: [u8; 3]| u32::from_be_bytes([r, g, b, 255]);
    match theme {
        SpaceTheme::Monochrome => frame::background(0xeeeeeeff, Some(0x141414ff)),
        SpaceTheme::Solid(color) => frame::background(opaque(color), None),
        SpaceTheme::Gradient(start, end) => frame::background(opaque(start), Some(opaque(end))),
    }
}

impl Browser {
    pub(super) fn theme_picker(
        &self,
        id: SpaceId,
        selected: SpaceTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let ink = rgba(self.colors().text);
        let swatches = SWATCHES.into_iter().enumerate().map(|(index, theme)| {
            div()
                .id(("space-color", index))
                .size(px(28.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .border_1()
                .border_color(gpui::transparent_black())
                .hover(move |button| button.border_color(ink))
                .when(theme == selected, |button| button.border_color(ink))
                .child(div().size(px(20.0)).rounded_full().bg(swatch(theme)))
                .on_click(cx.listener(move |browser, _, window, cx| {
                    browser.dismiss_popover(window, cx);
                    if let Some(space) = browser.store.session.space_mut(id) {
                        space.color_theme = theme;
                        browser.save_session();
                        cx.notify();
                    }
                }))
        });
        div().flex().justify_between().px_1().children(swatches)
    }
}
