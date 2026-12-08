mod player;

use std::{io::Read, sync::Arc, time::Duration};

use gpui::{
    AnyElement, App, Context, Div, Entity, Image, ImageFormat, MouseButton, MouseDownEvent,
    ObjectFit, SharedString, Stateful, canvas, div, img, prelude::*, px, relative, rgba,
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
const SWITCH_ICON_PX: f32 = 12.0;
const PLAY_BUTTON_PX: f32 = 26.0;
const ARTWORK_PX: f32 = 32.0;
const SEEK_HIT_HEIGHT_PX: f32 = 12.0;
const SEEK_TRACK_HEIGHT_PX: f32 = 3.0;
const SEEK_TRACK_ALPHA: u8 = 0x28;
const CARD_PADDING_PX: f32 = 8.0;
const HEADING_GAP_PX: f32 = 8.0;
const BUTTON_HIGHLIGHT_ALPHA: u8 = 0x2e;
const MAX_ARTWORK_BYTES: usize = 2 * 1024 * 1024;
const ARTWORK_TIMEOUT: Duration = Duration::from_secs(5);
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
    position: Option<f64>,
    duration: Option<f64>,
    artwork: Option<String>,
    index: usize,
    total: usize,
}

fn format_time(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;
    match hours {
        0 => format!("{minutes}:{secs:02}"),
        _ => format!("{hours}:{minutes:02}:{secs:02}"),
    }
}

fn decode_artwork(bytes: Vec<u8>) -> Option<Arc<Image>> {
    let format = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        ImageFormat::Png
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        ImageFormat::Jpeg
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        ImageFormat::Gif
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        ImageFormat::Webp
    } else {
        return None;
    };
    Some(Arc::new(Image::from_bytes(format, bytes)))
}

fn fetch_artwork(url: &str) -> Option<Arc<Image>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(ARTWORK_TIMEOUT))
        .build()
        .into();
    let response = agent.get(url).call().ok()?;
    let mut bytes = Vec::new();
    response
        .into_body()
        .into_reader()
        .take((MAX_ARTWORK_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.is_empty() || bytes.len() > MAX_ARTWORK_BYTES {
        return None;
    }
    decode_artwork(bytes)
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
        let candidates = self.candidates(cx);
        let active = self.current().active;
        let tab = self.player.shown(&candidates, active)?;
        let (index, total) = self.player.position(&candidates, active).unwrap_or((1, 1));
        let page = self.media_view(tab, cx)?.read(cx);
        let track = page.track();
        let title = track.map_or_else(|| page.title(), |track| track.title.clone().into());
        Some(Playing {
            tab,
            title,
            subtitle: subtitle(page),
            page: page.url().map(|url| url.to_string()).unwrap_or_default(),
            playback: playback(page),
            muted: page.audio().muted,
            position: track.and_then(|track| track.position),
            duration: track.and_then(|track| track.duration).filter(|d| *d > 0.0),
            artwork: track.and_then(|track| track.artwork.clone()),
            index,
            total,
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

    fn seek_media(&mut self, tab: TabId, position: f64, cx: &mut Context<Self>) {
        let Some(view) = self.media_view(tab, cx) else {
            return;
        };
        view.read(cx).seek(position);
        self.player.hold(tab);
        cx.notify();
    }

    fn cycle_media(&mut self, step: isize, cx: &mut Context<Self>) {
        let candidates = self.candidates(cx);
        let active = self.current().active;
        if self.player.cycle(&candidates, active, step).is_some() {
            cx.notify();
        }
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

    fn track_width_px(&self, paused: bool, has_artwork: bool) -> f32 {
        let dismiss = match paused {
            true => ROW_BUTTON_PX + HEADING_GAP_PX,
            false => 0.0,
        };
        let thumb = match has_artwork {
            true => ARTWORK_PX,
            false => ICON_PX,
        };
        let reserved = 2.0 * INSET_PX + 2.0 * CARD_PADDING_PX + thumb + HEADING_GAP_PX + dismiss;
        (self.sidebar_width_px() - reserved).max(0.0)
    }

    fn media_artwork(&self, playing: &Playing, cx: &mut Context<Self>) -> (AnyElement, bool) {
        if let Some(url) = &playing.artwork {
            match self.player.artwork_entry(url) {
                Some(Some(image)) => {
                    let tile = img(image)
                        .size(px(ARTWORK_PX))
                        .flex_none()
                        .rounded(px(CONTROL_CORNER_PX))
                        .object_fit(ObjectFit::Cover)
                        .into_any_element();
                    return (tile, true);
                }
                Some(None) => {}
                None if self.player.begin_artwork(url) => {
                    let url = url.clone();
                    let cache = self.player.artwork_cache();
                    cx.spawn(async move |browser, cx| {
                        let fetched_url = url.clone();
                        let image = cx
                            .background_executor()
                            .spawn(async move { fetch_artwork(&fetched_url) })
                            .await;
                        cache.borrow_mut().insert(url, image);
                        browser.update(cx, |_, cx| cx.notify()).ok();
                    })
                    .detach();
                }
                None => {}
            }
        }
        let fallback = site_icon(&self.favicons, &playing.page, rgba(self.colors().muted), cx);
        (fallback, false)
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
        has_artwork: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tab = playing.tab;
        let width_px = self.track_width_px(paused, has_artwork);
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

    fn seek_bar(&self, playing: &Playing, cx: &mut Context<Self>) -> Option<Div> {
        let duration = playing.duration?;
        let position = playing.position.unwrap_or(0.0).clamp(0.0, duration);
        let fraction = (position / duration).clamp(0.0, 1.0) as f32;
        let colors = self.colors();
        let tab = playing.tab;
        let bounds_slot = self.player.seek_bounds();
        let click_bounds = self.player.seek_bounds();
        let measure = canvas(
            move |bounds, _, _| bounds_slot.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let track = div()
            .relative()
            .w_full()
            .h(px(SEEK_HIT_HEIGHT_PX))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |browser, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let Some(bounds) = click_bounds.get() else {
                        return;
                    };
                    let width = f32::from(bounds.size.width);
                    if width <= 0.0 {
                        return;
                    }
                    let ratio =
                        (f32::from(event.position.x - bounds.origin.x) / width).clamp(0.0, 1.0);
                    browser.seek_media(tab, f64::from(ratio) * duration, cx);
                }),
            )
            .child(measure)
            .child(
                div()
                    .w_full()
                    .h(px(SEEK_TRACK_HEIGHT_PX))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(tint(colors.text, SEEK_TRACK_ALPHA))
                    .child(
                        div()
                            .h_full()
                            .w(relative(fraction))
                            .rounded_full()
                            .bg(rgba(colors.text)),
                    ),
            );
        let times = div()
            .flex()
            .items_center()
            .justify_between()
            .text_xs()
            .text_color(rgba(colors.muted))
            .child(format_time(position))
            .child(format_time(duration));
        Some(div().flex().flex_col().child(track).child(times))
    }

    fn switcher(&self, playing: &Playing, cx: &mut Context<Self>) -> Option<Div> {
        if playing.total <= 1 {
            return None;
        }
        let colors = self.colors();
        let prev = row_button(
            "mini-player-prev-tab",
            Icon::ChevronLeft
                .tinted(rgba(colors.muted))
                .size(px(SWITCH_ICON_PX)),
            colors,
        )
        .on_click(cx.listener(|browser, _, _, cx| browser.cycle_media(-1, cx)));
        let next = row_button(
            "mini-player-next-tab",
            Icon::ChevronRight
                .tinted(rgba(colors.muted))
                .size(px(SWITCH_ICON_PX)),
            colors,
        )
        .on_click(cx.listener(|browser, _, _, cx| browser.cycle_media(1, cx)));
        Some(
            div()
                .flex()
                .items_center()
                .gap_0p5()
                .child(prev)
                .child(
                    div()
                        .text_xs()
                        .text_color(rgba(colors.muted))
                        .child(format!("{}/{}", playing.index, playing.total)),
                )
                .child(next),
        )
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
            .children(self.switcher(playing, cx))
            .child(self.mute_button(playing, cx))
    }

    pub(super) fn mini_player(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let playing = self.playing(cx)?;
        let colors = self.colors();
        let (thumb, has_artwork) = self.media_artwork(&playing, cx);
        let paused = playing.playback == Playback::Paused;
        let heading = div()
            .flex()
            .items_center()
            .gap_2()
            .child(thumb)
            .child(self.track_details(&playing, paused, has_artwork, cx))
            .when(paused, |heading| heading.child(self.dismiss_button(cx)));
        let card = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_1p5()
            .p_2()
            .rounded(px(PANEL_CORNER_PX))
            .border_1()
            .border_color(rgba(colors.line))
            .bg(rgba(colors.surface))
            .shadow_sm()
            .on_mouse_down(
                MouseButton::Right,
                self.context_menu_opener(Target::Media(playing.tab), cx),
            )
            .child(heading)
            .children(self.seek_bar(&playing, cx))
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
