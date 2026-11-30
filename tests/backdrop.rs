use magpie::{
    backdrop::{Backdrop, Backdrops, Surfaces},
    darkmode::Mode,
};
use url::Url;

const WHITE: Backdrop = Backdrop::from_rgba(0xffffffff);
const NAVY: Backdrop = Backdrop::from_rgba(0x101830ff);
const CREAM: Backdrop = Backdrop::from_rgba(0xfdf6e3ff);
const SURFACES: Surfaces = Surfaces {
    theme: WHITE,
    dark: Backdrop::from_rgba(0x1f1f1fff),
};

fn url(text: &str) -> Url {
    Url::parse(text).unwrap()
}

fn remembering(page: &str, measured: Backdrop) -> Backdrops {
    let mut backdrops = Backdrops::default();
    backdrops.remember(&url(page), measured);
    backdrops
}

#[test]
fn an_unknown_site_follows_the_theme_until_measured() {
    let backdrops = Backdrops::default();

    assert_eq!(
        backdrops.choose(&url("https://new.example/"), Mode::Off, SURFACES),
        WHITE
    );
}

#[test]
fn a_measured_site_keeps_its_own_color_on_every_page_and_its_www_address() {
    let backdrops = remembering("https://www.night.example/home", NAVY);

    for page in ["https://night.example/other", "http://www.night.example/"] {
        assert_eq!(backdrops.choose(&url(page), Mode::Off, SURFACES), NAVY);
    }
    assert_eq!(
        backdrops.choose(&url("https://day.example/"), Mode::Off, SURFACES),
        WHITE
    );
}

#[test]
fn a_newer_measurement_replaces_the_old_one() {
    let mut backdrops = remembering("https://shifting.example/", NAVY);
    backdrops.remember(&url("https://shifting.example/later"), CREAM);

    assert_eq!(
        backdrops.choose(&url("https://shifting.example/"), Mode::Off, SURFACES),
        CREAM
    );
}

#[test]
fn forced_dark_always_uses_the_dark_surface() {
    let backdrops = remembering("https://bright.example/", CREAM);

    assert_eq!(
        backdrops.choose(&url("https://bright.example/"), Mode::Forced, SURFACES),
        SURFACES.dark
    );
}

#[test]
fn auto_dark_keeps_an_already_dark_site_and_darkens_a_light_one() {
    let mut backdrops = remembering("https://night.example/", NAVY);
    backdrops.remember(&url("https://bright.example/"), CREAM);

    let chosen = |page| backdrops.choose(&url(page), Mode::Auto, SURFACES);
    assert_eq!(chosen("https://night.example/"), NAVY);
    assert_eq!(chosen("https://bright.example/"), SURFACES.dark);
    assert_eq!(chosen("https://unknown.example/"), SURFACES.dark);
}

#[test]
fn pages_without_a_web_site_are_never_remembered() {
    let backdrops = remembering("file:///C:/notes.html", NAVY);

    assert_eq!(
        backdrops.choose(&url("file:///C:/notes.html"), Mode::Off, SURFACES),
        WHITE
    );
}
