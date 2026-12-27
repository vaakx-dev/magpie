use gpui::{Context, Div, div, prelude::*, px, rgba};

use super::{browser::Browser, frame, icon::Icon};

use crate::storage::session::{Link, Session, Space, SpaceId, SpaceTheme, Tab, TabId};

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

fn seed(session: &mut Session, private: bool) {
    session.spaces = THEMES
        .iter()
        .take(SEEDED_SPACES)
        .zip(1..)
        .map(|(theme, id)| space(SpaceId(id), theme))
        .collect();
    if private || !session.favorites.is_empty() {
        return;
    }
    let favorites = FAVORITES
        .iter()
        .zip(1..)
        .map(|((title, url), id)| {
            Tab::favorite(
                TabId(id),
                Link {
                    url: (*url).to_owned(),
                    title: (*title).to_owned(),
                },
            )
        })
        .collect();
    session.favorites.insert(Default::default(), favorites);
}

pub fn prepare(session: &mut Session, private: bool) {
    if session.spaces.is_empty() {
        seed(session, private);
    }
    if session.active_space().is_none() {
        session.active = session.spaces.first().map(|space| space.id);
    }
    for space in &mut session.spaces {
        if space.active_tab().is_none()
            && !session
                .favorites
                .get(&space.profile)
                .is_some_and(|tabs| tabs.iter().any(|tab| Some(tab.id) == space.active))
        {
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

#[cfg(test)]
#[test]
fn startup_keeps_shared_favorite_focus_and_leaves_private_spaces_empty() {
    let mut regular = Session::default();
    prepare(&mut regular, false);
    let id = regular.active_favorites()[0].id;
    regular.active = Some(regular.spaces[1].id);
    regular.spaces[1].active = Some(id);
    prepare(&mut regular, false);
    assert_eq!(regular.active_tab().map(|tab| tab.id), Some(id));
    let mut private = Session::default();
    prepare(&mut private, true);
    assert!(private.active_space().is_some());
    assert!(private.active_favorites().is_empty());
}
