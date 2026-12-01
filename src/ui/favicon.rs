use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
};

use gpui::{AnyElement, App, Context, Entity, Hsla, Image, ImageFormat, img, prelude::*, px};
use url::Url;

use super::icon::{ICON_PX, Icon};
use crate::{
    internal::{Page, icon},
    storage::favicon::Cache,
};
use magpie_engine::blocker::web_site;

const CORNER_PX: f32 = 3.0;

pub struct Favicons {
    cache: Cache,
    sites: HashMap<String, Option<Arc<Image>>>,
}

static MAGPIE: LazyLock<Arc<Image>> = LazyLock::new(|| image(icon::png().to_vec()));

fn image(png: Vec<u8>) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, png))
}

pub fn magpie() -> Arc<Image> {
    Arc::clone(&MAGPIE)
}

impl Favicons {
    pub fn new(cache: Cache) -> Self {
        Self {
            cache,
            sites: HashMap::new(),
        }
    }

    pub fn icon(&mut self, page: &str, cx: &mut Context<Self>) -> Option<Arc<Image>> {
        let page = Url::parse(page).ok()?;
        match Page::of(&page) {
            Some(_) => Some(magpie()),
            None => self.site_icon(&page, cx),
        }
    }

    fn site_icon(&mut self, page: &Url, cx: &mut Context<Self>) -> Option<Arc<Image>> {
        let site = web_site(page)?;
        if let Some(known) = self.sites.get(&site) {
            return known.clone();
        }
        self.sites.insert(site.clone(), None);
        self.read(site, cx);
        None
    }

    fn read(&self, site: String, cx: &mut Context<Self>) {
        let cache = self.cache.clone();
        cx.spawn(async move |favicons, cx| {
            let (site, png) = cx
                .background_executor()
                .spawn(async move {
                    let png = cache.read(&site);
                    (site, png)
                })
                .await;
            let Some(png) = png else {
                return;
            };
            favicons
                .update(cx, |favicons, cx| favicons.loaded(site, png, cx))
                .ok();
        })
        .detach();
    }

    fn loaded(&mut self, site: String, png: Vec<u8>, cx: &mut Context<Self>) {
        let unknown = self.sites.get(&site).is_some_and(Option::is_none);
        if unknown {
            self.sites.insert(site, Some(image(png)));
            cx.notify();
        }
    }

    fn save(&self, site: &str, png: &[u8], cx: &App) {
        let cache = self.cache.clone();
        let (site, png) = (site.to_owned(), png.to_vec());
        cx.background_spawn(async move {
            if let Err(error) = cache.write(&site, &png) {
                eprintln!("magpie: could not cache the favicon of {site}: {error}");
            }
        })
        .detach();
    }

    pub fn forget(&mut self, cx: &mut Context<Self>) {
        self.sites.clear();
        cx.notify();
    }

    pub fn store(&mut self, page: &Url, png: Vec<u8>, cx: &mut Context<Self>) {
        let Some(site) = web_site(page) else {
            return;
        };
        let fresh = image(png);
        let known = self
            .sites
            .get(&site)
            .and_then(Option::as_ref)
            .is_some_and(|known| known.id() == fresh.id());
        if known {
            return;
        }
        self.save(&site, fresh.bytes(), cx);
        self.sites.insert(site, Some(fresh));
        cx.notify();
    }
}

fn favicon(image: Option<Arc<Image>>, fallback: Hsla) -> AnyElement {
    match image {
        Some(image) => img(image)
            .size(px(ICON_PX))
            .flex_none()
            .rounded(px(CORNER_PX))
            .into_any_element(),
        None => Icon::Globe.tinted(fallback).into_any_element(),
    }
}

pub fn site_icon(
    favicons: &Entity<Favicons>,
    page: &str,
    fallback: impl Into<Hsla>,
    cx: &mut App,
) -> AnyElement {
    let image = favicons.update(cx, |favicons, cx| favicons.icon(page, cx));
    favicon(image, fallback.into())
}
