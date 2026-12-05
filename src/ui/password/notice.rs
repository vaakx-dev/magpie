use std::time::Duration;

use gpui::{Context, IntoElement, Task, div, prelude::*, px, rgba};

use crate::{
    internal::settings::Part,
    locale::{Locale, Text},
    ui::{browser::Browser, icon::Icon, surface::CONTROL_CORNER_PX},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    Copied(Part),
    Filled(String),
    FilledCodeCopied(String),
}

pub struct Shown {
    text: String,
    _hide: Task<()>,
}

const LINGER: Duration = Duration::from_millis(2400);

impl Notice {
    fn text(&self, locale: Locale) -> String {
        match self {
            Notice::Copied(Part::Username) => locale.text(Text::UsernameCopied).to_owned(),
            Notice::Copied(Part::Password) => locale.text(Text::PasswordCopied).to_owned(),
            Notice::Copied(Part::Code) => locale.text(Text::CodeCopied).to_owned(),
            Notice::Filled(name) => locale.fill(Text::Filled, name),
            Notice::FilledCodeCopied(name) => locale.fill(Text::FilledCodeCopied, name),
        }
    }
}

impl Browser {
    pub(in crate::ui) fn say(&mut self, notice: &Notice, cx: &mut Context<Self>) {
        let hide = cx.spawn(async move |browser, cx| {
            cx.background_executor().timer(LINGER).await;
            browser
                .update(cx, |browser, cx| {
                    browser.notice = None;
                    cx.notify();
                })
                .ok();
        });
        self.notice = Some(Shown {
            text: notice.text(self.locale()),
            _hide: hide,
        });
        cx.notify();
    }

    pub(in crate::ui) fn notice_toast(&self) -> Option<impl IntoElement> {
        let shown = self.notice.as_ref()?;
        let colors = self.colors();
        let toast = div()
            .px_3p5()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(CONTROL_CORNER_PX))
            .bg(rgba(colors.text))
            .text_color(rgba(colors.on_text))
            .text_xs()
            .child(Icon::Check.tinted(rgba(colors.on_text)))
            .child(shown.text.clone());
        Some(self.cutouts.see_through(CONTROL_CORNER_PX).child(toast))
    }
}
