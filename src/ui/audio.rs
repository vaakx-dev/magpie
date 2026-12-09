use gpui::{AnyElement, App, Context, prelude::*, px, rgba};

use super::{browser::Browser, icon::Icon, tab::row_button};
use crate::{
    storage::session::TabId,
    webview::{Audio, Volume},
};

const BADGE_ICON_PX: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sound {
    Playing,
    Muted,
}

fn sound(audio: &[Audio]) -> Option<Sound> {
    let muted = audio.iter().any(|pane| pane.muted);
    let playing = audio.iter().any(|pane| pane.playing);
    match (muted, playing) {
        (true, _) => Some(Sound::Muted),
        (false, true) => Some(Sound::Playing),
        (false, false) => None,
    }
}

impl Browser {
    fn sound(&self, id: TabId, cx: &App) -> Option<Sound> {
        let panes = self.live.get(&id)?;
        let audio: Vec<Audio> = panes
            .iter()
            .map(|pane| pane.view.read(cx).audio())
            .collect();
        sound(&audio)
    }

    pub(super) fn muted(&self, id: TabId, cx: &App) -> Option<bool> {
        let panes = self.live.get(&id)?;
        Some(panes.iter().any(|pane| pane.view.read(cx).audio().muted))
    }

    pub(super) fn tab_volume(&self, id: TabId, cx: &App) -> Volume {
        if let Some(panes) = self.live.get(&id)
            && let Some(first) = panes.first()
        {
            return first.view.read(cx).volume();
        }
        let stored = self
            .store
            .session
            .space_of(id)
            .and_then(|space| self.store.session.space(space))
            .and_then(|space| space.tab(id))
            .map_or(crate::webview::DEFAULT_VOLUME_PERCENT, |tab| tab.volume());
        Volume::new(stored)
    }

    pub(super) fn set_tab_volume(
        &mut self,
        id: TabId,
        percent: u8,
        persist: bool,
        cx: &mut Context<Self>,
    ) {
        let clamped = percent.min(100);
        if let Some(space) = self.store.session.space_of(id)
            && let Some(tab) = self
                .store
                .session
                .space_mut(space)
                .and_then(|space| space.tab_mut(id))
        {
            tab.set_volume(clamped);
            if persist {
                self.save_session();
            }
        }
        if let Some(panes) = self.live.get(&id) {
            for pane in panes {
                pane.view
                    .update(cx, |view, cx| view.set_volume(clamped, cx));
            }
        }
        cx.notify();
    }

    pub(super) fn toggle_sound(&mut self, id: TabId, cx: &mut Context<Self>) {
        if let Some(panes) = self.live.get(&id) {
            let mut next_effective = None;
            for pane in panes {
                pane.view.update(cx, |view, cx| {
                    view.toggle_mute(cx);
                    next_effective = Some(view.volume().effective());
                });
            }
            if let Some(level) = next_effective
                && let Some(space) = self.store.session.space_of(id)
                && let Some(tab) = self
                    .store
                    .session
                    .space_mut(space)
                    .and_then(|space| space.tab_mut(id))
            {
                tab.set_volume(level);
                self.save_session();
            }
            cx.notify();
            return;
        }
        let mut volume = self.tab_volume(id, cx);
        volume.toggle_mute();
        self.set_tab_volume(id, volume.effective(), true, cx);
    }

    pub(super) fn sound_badge(&self, id: TabId, cx: &mut Context<Self>) -> Option<AnyElement> {
        let sound = self.sound(id, cx)?;
        let colors = self.colors();
        let (icon, color) = match sound {
            Sound::Playing => (Icon::Volume, colors.text),
            Sound::Muted => (Icon::VolumeMuted, colors.muted),
        };
        let badge = row_button(
            ("sound", id.0),
            icon.tinted(rgba(color)).size(px(BADGE_ICON_PX)),
            colors,
        );
        let toggle = cx.listener(move |browser, _, _, cx| {
            cx.stop_propagation();
            browser.toggle_sound(id, cx);
        });
        Some(badge.on_click(toggle).into_any_element())
    }
}
