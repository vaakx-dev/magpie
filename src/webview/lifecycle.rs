use super::*;

impl WebView {
    pub fn capture(&mut self, cx: &mut Context<Self>) {
        let Some(native) = self
            .native
            .as_ref()
            .filter(|_| self.visibility != Visibility::Hidden)
        else {
            return;
        };
        let Some(page) = self.url.clone() else {
            return;
        };
        let captured = snapshot::capture(&native.webview);
        cx.spawn(async move |view, cx| {
            let page_jpeg = match captured.await {
                Ok(jpeg) => jpeg,
                Err(error) => {
                    return eprintln!("magpie: could not capture a page preview: {error}");
                }
            };
            match cx
                .background_spawn(async move { snapshot::shrink(&page_jpeg) })
                .await
            {
                Ok(Some(jpeg)) => view
                    .update(cx, |view, cx| view.keep(page, jpeg, cx))
                    .unwrap_or_default(),
                Ok(None) => {}
                Err(error) => eprintln!("magpie: could not shrink a page preview: {error}"),
            }
        })
        .detach();
    }

    fn keep(&self, page: Url, jpeg: Vec<u8>, cx: &mut Context<Self>) {
        if self.url.as_ref() == Some(&page) {
            cx.emit(Event::Snapshot { page, jpeg });
        }
    }

    pub(super) fn capture_once_painted(&mut self, cx: &mut Context<Self>) {
        self.settling = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(PAINT_SETTLE).await;
            view.update(cx, Self::capture).ok();
        });
    }

    pub fn show(&mut self, visibility: Visibility, cx: &mut Context<Self>) {
        if self.visibility == visibility {
            return;
        }
        match visibility {
            Visibility::Hidden => self.capture(cx),
            Visibility::Shown | Visibility::Focused => self.capture_once_painted(cx),
        }
        self.visibility = visibility;
        self.shown_or_hidden = Instant::now();
        if visibility != Visibility::Hidden && self.crashed {
            self.reload(cx);
        }
        match visibility {
            Visibility::Hidden => self.present(),
            _ => self.wake(cx),
        }
    }

    pub fn wake(&mut self, cx: &mut Context<Self>) {
        self.suspending = false;
        if self.asleep
            && let Some(native) = &self.native
        {
            native.resume();
            self.asleep = false;
            cx.notify();
        }
    }

    fn presented(&self) -> Visibility {
        match (self.crashed, &self.placement) {
            (false, Some(_)) => self.visibility,
            (true, _) | (_, None) => Visibility::Hidden,
        }
    }

    pub(super) fn crash(&mut self, failure: Failure, cx: &mut Context<Self>) {
        match failure {
            Failure::Page => {}
            Failure::Browser => self.lose_browser(),
        }
        self.end(cx);
    }

    pub(super) fn end(&mut self, cx: &mut Context<Self>) {
        self.crashed = true;
        self.loading = false;
        self.forget_page_state(cx);
        self.present();
        match self.revival.ended(Instant::now(), self.visibility) {
            Revive::Now => self.reload(cx),
            Revive::WhenShown => {}
        }
    }

    fn lose_browser(&mut self) {
        self.runtime.restart(self.generation);
        self.native = None;
    }

    pub(super) fn revive(&mut self) {
        if mem::take(&mut self.crashed) {
            self.present();
        }
    }

    pub(super) fn present(&mut self) {
        let presented = self.presented();
        let Some(native) = &self.native else {
            return;
        };
        if replace(&mut self.revealed, presented) {
            reveal(native, &self.runtime, presented);
        }
    }

    fn activity(&self) -> Activity {
        Activity {
            visibility: self.visibility,
            audio: self.audio,
            unchanged_for: self.shown_or_hidden.elapsed(),
        }
    }

    pub fn rest(&mut self, idle: Duration, cx: &mut Context<Self>) {
        let Some(native) = self.native.as_ref().filter(|_| !self.asleep) else {
            return;
        };
        if !self.activity().drowsy(idle) {
            return;
        }
        self.suspending = true;
        let suspended = native.suspend();
        cx.spawn(async move |view, cx| match suspended.await {
            Ok(true) => view.update(cx, Self::fall_asleep).unwrap_or_default(),
            Ok(false) => {}
            Err(error) => eprintln!("magpie: could not suspend a WebView2: {error}"),
        })
        .detach();
    }

    fn fall_asleep(&mut self, cx: &mut Context<Self>) {
        if !self.suspending {
            if let Some(native) = &self.native {
                native.resume();
            }
            return;
        }
        self.suspending = false;
        if self.visibility == Visibility::Hidden {
            self.asleep = true;
            cx.notify();
        }
    }

    pub(super) fn place(&mut self, placement: Placement) {
        let moved = self.placement.as_ref() != Some(&placement);
        if let Some(native) = self.native.as_ref().filter(|_| moved) {
            native.place(&placement);
        }
        self.placement = Some(placement);
        self.present();
    }

    pub(super) fn attach(&mut self, prepared: Prepared, cx: &mut Context<Self>) {
        let Prepared {
            native,
            generation,
            signals: mut receiver,
        } = prepared;
        native.paint(self.backdrop(self.url.as_ref()));
        if let Some(placement) = &self.placement {
            native.place(placement);
        }
        if let Some(url) = &self.url {
            native.navigate(url);
        }
        self.native = Some(native);
        self.generation = generation;
        self.crashed = false;
        self.revealed = Visibility::Hidden;
        self.present();
        self.pump = cx.spawn(async move |view, cx| {
            while let Some(signal) = receiver.next().await {
                let received = view.update(cx, |view, cx| {
                    if view.receive(signal, cx) {
                        cx.notify();
                    }
                });
                if received.is_err() {
                    return;
                }
            }
        });
    }
}
