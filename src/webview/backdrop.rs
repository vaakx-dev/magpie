use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_COLOR;
use windows::Win32::{
    Foundation::{COLORREF, HWND, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{DC_BRUSH, FillRect, GetStockObject, HBRUSH, HDC, SetDCBrushColor},
    UI::WindowsAndMessaging::{GWLP_USERDATA, GetClientRect, GetWindowLongPtrW, SetWindowLongPtrW},
};

use crate::backdrop::Backdrop;

const OPAQUE: u8 = 0xff;
const ERASED: LRESULT = LRESULT(1);

pub(super) fn page_color(backdrop: Backdrop) -> COREWEBVIEW2_COLOR {
    COREWEBVIEW2_COLOR {
        A: OPAQUE,
        R: backdrop.red,
        G: backdrop.green,
        B: backdrop.blue,
    }
}

fn colorref(backdrop: Backdrop) -> COLORREF {
    COLORREF(u32::from_le_bytes([
        backdrop.red,
        backdrop.green,
        backdrop.blue,
        0,
    ]))
}

pub(super) fn keep(backdrop: Backdrop, window: HWND) {
    unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, colorref(backdrop).0 as isize) };
}

fn kept_color(window: HWND) -> COLORREF {
    COLORREF(unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as u32)
}

pub(super) fn erase(window: HWND, context: WPARAM) -> LRESULT {
    let context = HDC(context.0 as _);
    let mut area = RECT::default();
    if unsafe { GetClientRect(window, &mut area) }.is_ok() {
        unsafe { SetDCBrushColor(context, kept_color(window)) };
        unsafe { FillRect(context, &area, HBRUSH(GetStockObject(DC_BRUSH).0)) };
    }
    ERASED
}
