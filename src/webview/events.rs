use super::*;
impl WebView {
    pub(super) fn visit(&self) -> Option<Visit> {
        Some(Visit {
            url: self.url.clone()?,
            title: self.title().to_string(),
        })
    }

    pub(super) fn forget_page_state(&mut self, cx: &mut Context<Self>) {
        self.matches = None;
        self.picker.set(None);
        self.settle_where(|_| Some(Access::Denied), cx);
    }

    fn start_loading(&mut self, page: &Url, cx: &mut Context<Self>) {
        self.paint(self.backdrop(Some(page)));
        self.revive();
        self.loading = true;
        self.blocked.set(0);
        self.track = None;
        self.login = Login::default();
        self.forget_page_state(cx);
    }

    fn follow_source(&mut self, url: Url, cx: &mut Context<Self>) {
        self.leave_origin(&url);
        self.url = Some(url);
        self.emit_visit(Event::Updated, cx);
    }

    fn retitle(&mut self, title: String, cx: &mut Context<Self>) -> bool {
        if !replace(&mut self.title, title) {
            return false;
        }
        self.emit_visit(Event::Updated, cx);
        true
    }

    fn finish_loading(&mut self, cx: &mut Context<Self>) {
        self.loading = false;
        self.capture_once_painted(cx);
        self.emit_visit(Event::Visited, cx);
    }

    fn emit_favicon(&self, png: Vec<u8>, cx: &mut Context<Self>) {
        if let Some(page) = self.url.clone() {
            cx.emit(Event::Favicon { page, png });
        }
    }

    pub(super) fn receive(&mut self, signal: Signal, cx: &mut Context<Self>) -> bool {
        match signal {
            Signal::Matches(matches) => replace(&mut self.matches, Some(matches)),
            Signal::History(history) => replace(&mut self.history, history),
            Signal::Audio(audio) => {
                self.volume.sync_native_muted(audio.muted);
                replace(&mut self.audio, audio)
            }
            Signal::Track(track) => replace(&mut self.track, Some(track)),
            Signal::Title(title) => self.retitle(title, cx),
            Signal::Started(page) => {
                self.start_loading(&page, cx);
                true
            }
            Signal::Cancelled => replace(&mut self.loading, false),
            Signal::Source(url) => {
                self.follow_source(url, cx);
                true
            }
            Signal::Finished => {
                self.finish_loading(cx);
                true
            }
            Signal::Permission(prompt) => {
                self.ask(prompt);
                true
            }
            Signal::Login(sighting) => {
                self.login.see(sighting);
                true
            }
            Signal::Crashed(failure) => {
                self.crash(failure, cx);
                true
            }
            relayed => {
                self.relay(relayed, cx);
                false
            }
        }
    }

    fn relay(&mut self, signal: Signal, cx: &mut Context<Self>) {
        match signal {
            Signal::Backdrop { page, backdrop } => self.remember_backdrop(&page, backdrop),
            Signal::Rewritten(url) => self.open(url, cx),
            Signal::Prompt(prompt) => ask_where_to_save(prompt, cx),
            Signal::Download(transfer) => cx.emit(Event::Download(transfer)),
            Signal::Zoom(step) => self.step_zoom(step, cx),
            Signal::ZoomDrifted => self.apply_zoom(),
            Signal::Favicon(png) => self.emit_favicon(png, cx),
            Signal::Link(url, shift, middle) => cx.emit(Event::Link(url, shift, middle)),
            Signal::Zapper(origin, session, edit) => {
                if self.picker.get() != Some(session) || self.origin().as_ref() != Some(&origin) {
                    return;
                }
                match edit {
                    Some(edit) => cx.emit(Event::Zapper(origin, edit)),
                    None => self.picker.set(None),
                }
            }
            Signal::Opened(url, disposition) => cx.emit(Event::Opened(url, disposition)),
            Signal::Copied(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            Signal::DownloadVideo(url) => cx.emit(Event::DownloadVideo(url)),
            Signal::Shortcut(keystroke) => self.runtime.press(keystroke, cx),
            Signal::Focused => cx.emit(Event::Focused),
            Signal::SponsorBlock(request) => self.answer(request, cx),
            Signal::Reader(style) => cx.emit(Event::ReaderStyle(style)),
            Signal::Fullscreen(contains) => cx.emit(Event::Fullscreen(contains)),
            Signal::Internal(message) => cx.emit(Event::Internal(message)),
            Signal::Submitted(submission) => cx.emit(Event::Submitted(submission)),
            Signal::Matches(_)
            | Signal::History(_)
            | Signal::Audio(_)
            | Signal::Track(_)
            | Signal::Title(_)
            | Signal::Started(_)
            | Signal::Source(_)
            | Signal::Finished
            | Signal::Cancelled
            | Signal::Permission(_)
            | Signal::Login(_)
            | Signal::Crashed(_) => {}
        }
    }
}
