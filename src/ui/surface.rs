use gpui::{Div, ElementId, MouseButton, Rgba, Stateful, div, prelude::*, px, rgba};

use crate::{config::Scheme, storage::session::SpaceTheme};

const PANEL_WIDTH_PX: f32 = 264.0;
pub const PANEL_PADDING_PX: f32 = 4.0;
pub const PANEL_CORNER_PX: f32 = 8.0;
pub const CONTROL_CORNER_PX: f32 = 6.0;
pub const INNER_CORNER_PX: f32 = 4.0;
pub const PAGE_CORNER_PX: f32 = 8.0;
pub const ROW_HEIGHT_PX: f32 = 28.0;
const BUTTON_HEIGHT_PX: f32 = 28.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    pub frame_end: Option<u32>,
    pub frame: u32,
    pub canvas: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub row_active: u32,
    pub row_hover: u32,
    pub overlay: u32,
    pub overlay_pressed: u32,
    pub line: u32,
    pub surface: u32,
    pub surface_hover: u32,
    pub raised: u32,
    pub raised_hover: u32,
    pub scrim: u32,
    pub switch_off: u32,
    pub on_text: u32,
}

const LIGHT: Colors = Colors {
    frame_end: None,
    frame: 0xeeeeeeff,
    canvas: 0xf7f7f7ff,
    text: 0x141414ff,
    muted: 0x666666ff,
    faint: 0x14141459,
    row_active: 0xffffffff,
    row_hover: 0xffffff80,
    overlay: 0x14141414,
    overlay_pressed: 0x1414140d,
    line: 0x1414141a,
    surface: 0xffffffff,
    surface_hover: 0xffffff99,
    raised: 0xeaeaeaff,
    raised_hover: 0x1414141f,
    scrim: 0xeeeeee99,
    switch_off: 0x66666680,
    on_text: 0xffffffff,
};

const DARK: Colors = Colors {
    frame_end: None,
    frame: 0x141414ff,
    canvas: 0x1a1a1aff,
    text: 0xf2f2f2ff,
    muted: 0x969696ff,
    faint: 0xf2f2f259,
    row_active: 0x2a2a2aff,
    row_hover: 0x2a2a2a80,
    overlay: 0xf2f2f214,
    overlay_pressed: 0xf2f2f20d,
    line: 0xf2f2f21a,
    surface: 0x1f1f1fff,
    surface_hover: 0x2a2a2aff,
    raised: 0x2a2a2aff,
    raised_hover: 0xf2f2f21f,
    scrim: 0x14141499,
    switch_off: 0x96969680,
    on_text: 0x141414ff,
};

pub fn colors(scheme: Scheme) -> &'static Colors {
    match scheme {
        Scheme::Light => &LIGHT,
        Scheme::Dark => &DARK,
    }
}

fn blend(base: u32, tint: [u8; 3], percent: u16) -> u32 {
    let mut channels = base.to_be_bytes();
    for (channel, color) in channels.iter_mut().zip(tint) {
        *channel =
            ((u16::from(*channel) * (100 - percent) + u16::from(color) * percent + 50) / 100) as u8;
    }
    u32::from_be_bytes(channels)
}

fn luminance(color: [u8; 3]) -> f64 {
    let [r, g, b] = color.map(|byte| {
        let value = f64::from(byte) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn foreground(scheme: Scheme, background: f64, ratio: f64) -> u32 {
    let target = match scheme {
        Scheme::Light => (background + 0.05) / ratio - 0.05,
        Scheme::Dark => (background + 0.05) * ratio - 0.05,
    };
    let srgb = if target <= 0.0031308 {
        12.92 * target
    } else {
        1.055 * target.powf(1.0 / 2.4) - 0.055
    } * 255.0;
    let byte = match scheme {
        Scheme::Light => srgb.floor() as u8,
        Scheme::Dark => srgb.ceil() as u8,
    };
    u32::from_be_bytes([byte, byte, byte, 255])
}

pub fn space_colors(scheme: Scheme, theme: SpaceTheme) -> Colors {
    let base = *colors(scheme);
    let (start, end) = match theme {
        SpaceTheme::Monochrome => return base,
        SpaceTheme::Solid(color) => (color, None),
        SpaceTheme::Gradient(first, last) => (first, Some(last)),
    };
    let frame = blend(base.frame, start, 18);
    let frame_end = end.map(|stop| blend(base.frame, stop, 18));
    let canvas = blend(base.canvas, start, 18);
    let row_active = blend(base.row_active, start, 14);
    let [r, g, b, _] = row_active.to_be_bytes();
    let row_hover = blend(frame, [r, g, b], 55);
    let [r, g, b, _] = frame.to_be_bytes();
    let mut bound = [r, g, b];
    for background in [
        frame_end.unwrap_or(frame),
        canvas,
        row_active,
        row_hover,
        base.raised,
        base.surface,
    ] {
        for (channel, value) in bound.iter_mut().zip(background.to_be_bytes()) {
            *channel = match scheme {
                Scheme::Light => value.min(*channel),
                Scheme::Dark => value.max(*channel),
            };
        }
    }
    let [r, g, b] = bound;
    let [x, y, z, _] = base.text.to_be_bytes();
    let [r, g, b, _] = blend(u32::from_be_bytes([r, g, b, 255]), [x, y, z], 13).to_be_bytes();
    let extreme = luminance([r, g, b]);
    let faint = foreground(scheme, extreme, 3.05);
    Colors {
        frame,
        frame_end,
        canvas,
        row_active,
        row_hover,
        muted: foreground(scheme, extreme, 4.55),
        faint,
        line: faint,
        ..base
    }
}

pub fn tint(color: u32, alpha: u8) -> Rgba {
    rgba((color & !0xff) | u32::from(alpha))
}

pub fn surface(colors: &Colors) -> Div {
    div()
        .bg(rgba(colors.surface))
        .border_1()
        .border_color(rgba(colors.line))
        .text_color(rgba(colors.text))
        .shadow_2xl()
}

pub fn text_button(
    id: impl Into<ElementId>,
    label: &'static str,
    colors: &Colors,
) -> Stateful<Div> {
    let hover = colors.raised_hover;
    div()
        .id(id)
        .h(px(BUTTON_HEIGHT_PX))
        .px_3()
        .flex()
        .items_center()
        .rounded(px(CONTROL_CORNER_PX))
        .border_1()
        .border_color(rgba(colors.line))
        .bg(rgba(colors.raised))
        .cursor_pointer()
        .hover(move |button| button.bg(rgba(hover)))
        .child(label)
}

pub fn panel(colors: &Colors) -> Div {
    surface(colors)
        .w(px(PANEL_WIDTH_PX))
        .p(px(PANEL_PADDING_PX))
        .flex()
        .flex_col()
        .gap_0p5()
        .rounded(px(PANEL_CORNER_PX))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio(a: u32, b: u32) -> f64 {
        let brightness = |color: u32| {
            let [r, g, b, alpha] = color.to_be_bytes();
            assert_eq!(alpha, 255);
            let linear = |c: u8| {
                let v = f64::from(c) / 255.0;
                if c <= 10 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.05 + 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
        };
        let (a, b) = (brightness(a), brightness(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn space_theme_monochrome_preserves_the_complete_palette() {
        for (scheme, expected, frame) in [
            (Scheme::Light, LIGHT, 0xeeeeeeff),
            (Scheme::Dark, DARK, 0x141414ff),
        ] {
            let actual = space_colors(scheme, SpaceTheme::default());
            assert_eq!(actual, expected);
            assert_eq!(actual.frame, frame);
            assert!(actual.frame_end.is_none());
        }
    }

    fn check_contrast(colors: Colors, background: u32) {
        for (ink, minimum) in [
            (colors.text, 4.5),
            (colors.muted, 4.5),
            (colors.faint, 3.0),
            (colors.line, 3.0),
        ] {
            assert!(
                ratio(ink, background) >= minimum,
                "{ink:08x} on {background:08x}"
            );
        }
    }

    #[test]
    fn space_theme_contrast_holds_on_rows_and_between_opposing_stops() {
        let stops = [
            [0; 3],
            [255; 3],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [0, 255, 255],
            [255, 0, 255],
            [255, 255, 0],
            [127; 3],
            [13, 4, 28],
        ];
        for scheme in [Scheme::Dark, Scheme::Light] {
            for start in stops {
                let solid = space_colors(scheme, SpaceTheme::Solid(start));
                assert!(solid.frame_end.is_none());
                for end in stops {
                    let palette = space_colors(scheme, SpaceTheme::Gradient(start, end));
                    let last = palette.frame_end.expect("second stop");
                    assert_eq!(palette.frame, solid.frame);
                    assert_eq!(last, space_colors(scheme, SpaceTheme::Solid(end)).frame);
                    for colors in [solid, palette] {
                        for bg in [
                            colors.frame,
                            colors.canvas,
                            colors.row_hover,
                            colors.row_active,
                            colors.surface,
                            colors.raised,
                        ] {
                            check_contrast(colors, bg);
                        }
                    }
                    for step in 0..=32 {
                        let mut bg = palette.frame.to_be_bytes();
                        for (channel, to) in bg.iter_mut().zip(last.to_be_bytes()) {
                            *channel =
                                ((u16::from(*channel) * (32 - step) + u16::from(to) * step + 16)
                                    / 32) as u8;
                        }
                        check_contrast(palette, u32::from_be_bytes(bg));
                    }
                }
            }
        }
    }
}
