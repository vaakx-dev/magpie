use gpui::{Context, FocusHandle, Subscription, Window};
use windows::Win32::{
    Foundation::HWND,
    UI::Input::Ime::{HIMC, IACE_DEFAULT, ImmAssociateContextEx},
};

use crate::webview::window_handle;

const DETACH: u32 = 0;

pub struct Lock {
    window: HWND,
    _subscriptions: [Subscription; 2],
}

fn associate(window: HWND, flags: u32) {
    if let Err(error) = unsafe { ImmAssociateContextEx(window, HIMC::default(), flags) }.ok() {
        eprintln!("magpie: could not switch the input method: {error}");
    }
}

impl Lock {
    pub fn new<T: 'static>(
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Option<Self> {
        let hwnd = window_handle(window).ok()?;
        if focus.is_focused(window) {
            associate(hwnd, DETACH);
        }
        let subscriptions = [
            cx.on_focus(focus, window, move |_, _, _| associate(hwnd, DETACH)),
            cx.on_blur(focus, window, move |_, _, _| associate(hwnd, IACE_DEFAULT)),
        ];
        Some(Self {
            window: hwnd,
            _subscriptions: subscriptions,
        })
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        associate(self.window, IACE_DEFAULT);
    }
}
