use std::{cell::RefCell, rc::Rc};

use webview2_com::{
    FrameChildFrameCreatedEventHandler, FrameCreatedEventHandler,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_4, ICoreWebView2Frame, ICoreWebView2Frame2, ICoreWebView2Frame7,
        ICoreWebView2FrameCreatedEventArgs,
    },
};
use windows::core::{BOOL, HSTRING, Interface, Result};

use super::{native::Native, script::Slot};

pub const DEFAULT_PERCENT: u8 = 75;
pub const MAX_PERCENT: u8 = 100;

const SCRIPT: &str = include_str!("volume.js");

/// Per-tab volume state (`0..=100%`) with mute toggle that remembers the last non-zero level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volume {
    level: u8,
    muted: bool,
    restore: u8,
}

impl Default for Volume {
    fn default() -> Self {
        Self::new(DEFAULT_PERCENT)
    }
}

impl Volume {
    pub fn new(percent: u8) -> Self {
        let clamped = percent.min(MAX_PERCENT);
        match clamped {
            0 => Self {
                level: 0,
                muted: true,
                restore: DEFAULT_PERCENT,
            },
            level => Self {
                level,
                muted: false,
                restore: level,
            },
        }
    }

    pub fn effective(self) -> u8 {
        match self.muted {
            true => 0,
            false => self.level,
        }
    }

    pub fn is_muted(self) -> bool {
        self.muted || self.level == 0
    }

    pub fn gain(self) -> f32 {
        f32::from(self.effective()) / f32::from(MAX_PERCENT)
    }

    pub fn set(&mut self, percent: u8) {
        let clamped = percent.min(MAX_PERCENT);
        if clamped == 0 {
            self.level = 0;
            self.muted = true;
        } else {
            self.level = clamped;
            self.restore = clamped;
            self.muted = false;
        }
    }

    pub fn mute(&mut self) {
        if !self.muted && self.level > 0 {
            self.restore = self.level;
        }
        self.muted = true;
    }

    pub fn unmute(&mut self) {
        self.muted = false;
        if self.level == 0 {
            self.level = self.restore.clamp(1, MAX_PERCENT);
        }
    }

    pub fn toggle_mute(&mut self) {
        match self.is_muted() {
            true => self.unmute(),
            false => self.mute(),
        }
    }

    pub fn sync_native_muted(&mut self, native_muted: bool) {
        match native_muted {
            true => self.mute(),
            false if self.muted => self.unmute(),
            false => {}
        }
    }
}

pub fn source(volume: Volume) -> String {
    format!("({SCRIPT})({:.4});", volume.gain())
}

#[derive(Clone, Default)]
struct FrameList(Rc<RefCell<Vec<ICoreWebView2Frame>>>);

impl FrameList {
    fn is_live(frame: &ICoreWebView2Frame) -> bool {
        let mut destroyed = BOOL::default();
        unsafe { frame.IsDestroyed(&mut destroyed) }.is_ok() && !destroyed.as_bool()
    }

    fn push(&self, frame: ICoreWebView2Frame) {
        let mut frames = self.0.borrow_mut();
        frames.retain(Self::is_live);
        frames.push(frame);
    }

    fn execute(&self, script: &HSTRING) {
        let mut frames = self.0.borrow_mut();
        frames.retain(Self::is_live);
        for frame in frames.iter() {
            if let Ok(frame2) = frame.cast::<ICoreWebView2Frame2>() {
                let _ = unsafe { frame2.ExecuteScript(script, None) };
            }
        }
    }

    fn watch_children(&self, frame: &ICoreWebView2Frame) -> Result<()> {
        let frames = self.clone();
        let handler =
            FrameChildFrameCreatedEventHandler::create(Box::new(move |_, args| frames.adopt(args)));
        unsafe {
            frame
                .cast::<ICoreWebView2Frame7>()?
                .add_FrameCreated(&handler, &mut 0)
        }
    }

    fn adopt(&self, created: Option<ICoreWebView2FrameCreatedEventArgs>) -> Result<()> {
        let Some(created) = created else {
            return Ok(());
        };
        let frame = unsafe { created.Frame() }?;
        self.push(frame.clone());
        let _ = self.watch_children(&frame);
        Ok(())
    }
}

#[derive(Default)]
pub struct VolumeControl {
    script: Slot,
    frames: FrameList,
    applied: Option<Volume>,
    wired: bool,
}

impl VolumeControl {
    fn wire_frames(&mut self, native: &Native) -> Result<()> {
        if self.wired {
            return Ok(());
        }
        let frames = self.frames.clone();
        let handler = FrameCreatedEventHandler::create(Box::new(move |_, args| frames.adopt(args)));
        unsafe {
            native
                .webview
                .cast::<ICoreWebView2_4>()?
                .add_FrameCreated(&handler, &mut 0)
        }?;
        self.wired = true;
        Ok(())
    }

    pub fn apply(&mut self, native: &Native, volume: Volume) -> Result<()> {
        self.wire_frames(native)?;
        if self.applied == Some(volume) {
            return Ok(());
        }
        self.applied = Some(volume);
        if volume.is_muted() {
            native.mute();
        } else {
            native.unmute();
        }
        let script = source(volume);
        let hscript = HSTRING::from(&script);
        native.fill(&self.script, &script)?;
        let _ = unsafe { native.webview.ExecuteScript(&hscript, None) };
        self.frames.execute(&hscript);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_volume_is_75_percent_unmuted() {
        let vol = Volume::default();
        assert_eq!(vol.effective(), 75);
        assert!(!vol.is_muted());
        assert!((vol.gain() - 0.75).abs() < 1e-6);
    }

    #[test]
    fn volume_clamps_above_100_and_zero_mutes_without_losing_restore() {
        let mut vol = Volume::default();
        vol.set(140);
        assert_eq!(vol.effective(), 100);
        assert!(!vol.is_muted());

        vol.set(42);
        assert_eq!(vol.effective(), 42);

        vol.set(0);
        assert_eq!(vol.effective(), 0);
        assert!(vol.is_muted());

        vol.toggle_mute();
        assert!(!vol.is_muted());
        assert_eq!(vol.effective(), 42);
    }

    #[test]
    fn mute_and_unmute_restore_previous_nonzero_level() {
        let mut vol = Volume::new(60);
        vol.mute();
        assert!(vol.is_muted());
        assert_eq!(vol.effective(), 0);

        vol.unmute();
        assert!(!vol.is_muted());
        assert_eq!(vol.effective(), 60);
    }

    #[test]
    fn starting_at_zero_unmutes_to_default_75() {
        let mut vol = Volume::new(0);
        assert!(vol.is_muted());
        assert_eq!(vol.effective(), 0);

        vol.unmute();
        assert!(!vol.is_muted());
        assert_eq!(vol.effective(), DEFAULT_PERCENT);
    }
}
