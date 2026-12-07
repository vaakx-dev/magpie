mod player;

use gpui::{
    AnyElement, App, Context, Div, Entity, MouseButton, SharedString, Stateful, div, prelude::*,
    px, rgba,
};

pub use player::{Candidate, Player};

use super::{
    browser::Browser,
    context_menu::Target,
    favicon::site_icon,
    frame::INSET_PX,
    icon::{ICON_PX, Icon},
    marquee::{Marquee, marquee},
    surface::{CONTROL_CORNER_PX, PANEL_CORNER_PX, tint},
    tab::{ROW_BUTTON_PX, row_button},
    toolbar::icon_button,
};
use crate::{
    storage::session::TabId,
    webview::{
        WebView,
        media::{Control, Playback},
    },
};
use magpie_engine::blocker::site;

const CONTROL_ICON_PX: f32 = 14.0;
const PLAY_BUTTON_PX: f32 = 26.0;
const CARD_PADDING_PX: f32 = 8.0;
const HEADING_GAP_PX: f32 = 8.0;
const BUTTON_HIGHLIGHT_ALPHA: u8 = 0x2e;
const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;
const PREVIOUS: Skip = Skip {
    id: "mini-player-previous",
    icon: Icon::SkipBack,
    control: Control::Previous,
};
const NEXT: Skip = Skip {
    id: "mini-player-next",
    icon: Icon::SkipForward,
    control: Control::Next,
};

struct Skip {
    id: &'static str,
    icon: Icon,
    control: Control,
}

struct Playing {
    tab: TabId,
    title: SharedString,
    subtitle: SharedString,
    page: String,
    playback: Playback,
    muted: bool,
}

fn playback(view: &WebView) -> Playback {
    match (view.track(), view.audio().playing) {
        (Some(track), _) => track.state,
        (None, true) => Playback::Playing,
        (None, false) => Playback::Paused,
    }
}

fn subtitle(view: &WebView) -> SharedString {
    let artist = view.track().map(|track| track.artist.clone());
    let host = || view.url().and_then(site).unwrap_or_default();
    artist
        .filter(|artist| !artist.is_empty())
        .unwrap_or_else(host)
        .into()
}

fn line_id(tab: TabId, text: &str) -> u64 {
    text.as_bytes()
        .iter()
        .fold(FNV_OFFSET ^ tab.0, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
        })
}

fn toggle_icon(playback: Playback) -> Icon {
    match playback {
        Playback::Playing => Icon::Pause,
        Playback::Paused => Icon::Play,
    }
}

impl Browser {
    fn media_view(&self, tab: TabId, cx: &App) -> Option<&Entity<WebView>> {
        let panes = self.live.get(&tab)?;
        let views = || panes.iter().map(|pane| &pane.view);
        let playing = views().find(|view| view.read(cx).audio().playing);
        playing.or_else(|| views().find(|view| view.read(cx).track().is_some()))
    }

    fn candidates(&self, cx: &App) -> Vec<Candidate> {
        self.store
            .session
            .spaces
            .iter()
            .flat_map(|space| space.tabs())
            .filter_map(|tab| {
                let view = self.media_view(tab.id, cx)?.read(cx);
                Some(Candidate {
                    tab: tab.id,
                    playing: view.audio().playing,
                })
            })
            .collect()
    }

    fn playing(&self, cx: &App) -> Option<Playing> {
        let tab = self
            .player
            .shown(&self.candidates(cx), self.current().active)?;
        let page = self.media_view(tab, cx)?.read(cx);
        let title = page
            .track()
            .map_or_else(|| page.title(), |track| track.title.clone().into());
        Some(Playing {
            tab,
            title,
            subtitle: subtitle(page),
            page: page.url().map(|url| url.to_string()).unwrap_or_default(),
            playback: playback(page),
            muted: page.audio().muted,
        })
    }

    pub(super) fn media_playback(&self, tab: TabId, cx: &App) -> Option<Playback> {
        Some(playback(self.media_view(tab, cx)?.read(cx)))
    }

    pub(super) fn media_url(&self, tab: TabId, cx: &App) -> Option<String> {
        self.media_view(tab, cx)?
            .read(cx)
            .url()
            .map(ToString::to_string)
    }

    pub(super) fn control_media(&mut self, tab: TabId, control: Control, cx: &mut Context<Self>) {
        let Some(view) = self.media_view(tab, cx) else {
            return;
        };
        view.read(cx).control(control);
        self.player.hold(tab);
        cx.notify();
    }

    pub(super) fn dismiss_media(&mut self, cx: &mut Context<Self>) {
        self.player.release();
        cx.notify();
    }

    fn measure_media_title(&mut self, text: &str, width_px: f32, cx: &mut Context<Self>) {
        if self.player.measure_title(text, width_px) {
            cx.notify();
        }
    }

    fn measure_media_subtitle(&mut self, text: &str, width_px: f32, cx: &mut Context<Self>) {
        if self.player.measure_subtitle(text, width_px) {
            cx.notify();
        }
    }

    fn track_width_px(&self, paused: bool) -> f32 {
        let dismiss = match paused {
            true => ROW_BUTTON_PX + HEADING_GAP_PX,
            false => 0.0,
        };
        let reserved = 2.0 * INSET_PX + 2.0 * CARD_PADDING_PX + ICON_PX + HEADING_GAP_PX + dismiss;
        (self.sidebar_width_px() - reserved).max(0.0)
    }

    fn skip_button(&self, tab: TabId, skip: Skip, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let glyph = skip
            .icon
            .tinted(rgba(colors.text))
            .size(px(CONTROL_ICON_PX));
        let control = skip.control;
        row_button(skip.id, glyph, colors)
            .on_click(cx.listener(move |browser, _, _, cx| browser.control_media(tab, control, cx)))
    }

    fn play_button(&self, playing: &Playing, cx: &mut Context<Self>) -> Stateful<Div> {
        let tab = playing.tab;
        let colors = self.colors();
        let ink = colors.text;
        let glyph = toggle_icon(playing.playback)
            .tinted(rgba(colors.on_text))
            .size(px(CONTROL_ICON_PX));
        div()
            .id("mini-player-toggle")
            .size(px(PLAY_BUTTON_PX))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(ink))
            .hover(move |button| button.bg(tint(ink, 0xd9)))
            .on_click(
                cx.listener(move |browser, _, _, cx| {
                    browser.control_media(tab, Control::Toggle, cx)
                }),
            )
            .child(glyph)
    }

    fn mute_button(&self, playing: &Playing, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let (icon, color) = match playing.muted {
            true => (Icon::VolumeMuted, colors.muted),
            false => (Icon::Volume, colors.text),
        };
        let tab = playing.tab;
        let glyph = icon.tinted(rgba(color)).size(px(CONTROL_ICON_PX));
        row_button("mini-player-mute", glyph, colors)
            .on_click(cx.listener(move |browser, _, _, cx| browser.toggle_sound(tab, cx)))
    }

    fn dismiss_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = self.colors();
        let glyph = Icon::X.tinted(rgba(colors.muted)).size(px(CONTROL_ICON_PX));
        row_button("mini-player-dismiss", glyph, colors)
            .on_click(cx.listener(|browser, _, _, cx| browser.dismiss_media(cx)))
    }

    fn title_line(&self, playing: &Playing, width_px: f32, cx: &Context<Self>) -> Div {
        let browser = cx.weak_entity();
        let text = playing.title.clone();
        let measured_text = text.clone();
        let line = Marquee {
            id: ("mini-player-title", line_id(playing.tab, &text)).into(),
            text,
            width_px,
            text_px: self.player.title_px(&playing.title),
        };
        marquee(line, move |text_px, cx| {
            browser
                .update(cx, |browser, cx| {
                    browser.measure_media_title(&measured_text, text_px, cx)
                })
                .ok();
        })
        .font_weight(gpui::FontWeight::MEDIUM)
    }

    fn subtitle_line(&self, playing: &Playing, width_px: f32, cx: &Context<Self>) -> Div {
        let browser = cx.weak_entity();
        let text = playing.subtitle.clone();
        let measured_text = text.clone();
        let line = Marquee {
            id: ("mini-player-subtitle", line_id(playing.tab, &text)).into(),
            text,
            width_px,
            text_px: self.player.subtitle_px(&playing.subtitle),
        };
        marquee(line, move |text_px, cx| {
            browser
                .update(cx, |browser, cx| {
                    browser.measure_media_subtitle(&measured_text, text_px, cx)
                })
                .ok();
        })
        .text_xs()
        .text_color(rgba(self.colors().muted))
    }

    fn track_details(
        &self,
        playing: &Playing,
        paused: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tab = playing.tab;
        let width_px = self.track_width_px(paused);
        div()
            .id("mini-player-track")
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .cursor_pointer()
            .on_click(cx.listener(move |browser, _, _, cx| browser.activate(tab, cx)))
            .child(self.title_line(playing, width_px, cx))
            .child(self.subtitle_line(playing, width_px, cx))
    }

    fn transport(&self, playing: &Playing, cx: &mut Context<Self>) -> Div {
        let tab = playing.tab;
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(self.skip_button(tab, PREVIOUS, cx))
            .child(self.play_button(playing, cx))
            .child(self.skip_button(tab, NEXT, cx))
            .child(div().flex_1())
            .child(self.mute_button(playing, cx))
    }

    pub(super) fn mini_player(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let playing = self.playing(cx)?;
        let colors = self.colors();
        let favicon = site_icon(&self.favicons, &playing.page, rgba(colors.muted), cx);
        let paused = playing.playback == Playback::Paused;
        let heading = div()
            .flex()
            .items_center()
            .gap_2()
            .child(favicon)
            .child(self.track_details(&playing, paused, cx))
            .when(paused, |heading| heading.child(self.dismiss_button(cx)));
        let card = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_1p5()
            .p_2()
            .rounded(px(PANEL_CORNER_PX))
            .bg(rgba(colors.row_active))
            .shadow_sm()
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(Target::Media(playing.tab), cx),
            )
            .child(heading)
            .child(self.transport(&playing, cx));
        Some(card.into_any_element())
    }

    pub(super) fn mini_player_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let playing = self.playing(cx)?;
        let tab = playing.tab;
        let colors = self.colors();
        let button =
            icon_button("mini-player-button", toggle_icon(playing.playback), colors)
                .bg(tint(colors.text, BUTTON_HIGHLIGHT_ALPHA))
                .on_click(cx.listener(move |browser, _, _, cx| {
                    browser.control_media(tab, Control::Toggle, cx)
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    self.context_menu_opener(Target::Media(tab), cx),
                );
        Some(button.into_any_element())
    }
}
