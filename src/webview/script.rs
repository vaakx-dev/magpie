use std::{cell::RefCell, future::Future, mem, rc::Rc};

use futures::{FutureExt, channel::oneshot, future};
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, Microsoft::Web::WebView2::Win32::*,
};
use windows::core::{HSTRING, Result};

use super::native::Native;

pub struct Registration(oneshot::Receiver<()>);

#[derive(Default)]
pub struct Registrations(RefCell<Vec<Registration>>);

#[derive(Default)]
pub struct Slot(Rc<RefCell<Option<String>>>);

pub fn add(
    webview: &ICoreWebView2,
    source: &str,
    added: impl FnOnce(Result<String>) -> Result<()> + 'static,
) -> Result<Registration> {
    let (registered, registration) = oneshot::channel();
    let completed =
        AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |result, id| {
            let outcome = added(result.map(|()| id));
            registered.send(()).ok();
            outcome
        }));
    unsafe { webview.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(source), &completed) }?;
    Ok(Registration(registration))
}

pub fn remove(webview: &ICoreWebView2, id: &str) -> Result<()> {
    unsafe { webview.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(id)) }
}

impl Registrations {
    pub fn track(&self, registration: Registration) {
        let mut pending = self.0.borrow_mut();
        pending.retain_mut(|earlier| matches!(earlier.0.try_recv(), Ok(None)));
        pending.push(registration);
    }

    pub fn settled(&self) -> impl Future<Output = ()> + use<> {
        let pending = mem::take(&mut *self.0.borrow_mut());
        future::join_all(pending.into_iter().map(|registration| registration.0)).map(drop)
    }
}

impl Slot {
    pub fn clear(&self, webview: &ICoreWebView2) -> Result<()> {
        match self.0.borrow_mut().take() {
            Some(id) => remove(webview, &id),
            None => Ok(()),
        }
    }

    pub fn replace(&self, webview: &ICoreWebView2, source: &str) -> Result<Registration> {
        self.clear(webview)?;
        let slot = Rc::clone(&self.0);
        add(webview, source, move |result| {
            *slot.borrow_mut() = Some(result?);
            Ok(())
        })
    }
}

impl Native {
    pub fn install(&self, source: &str) -> Result<()> {
        let registration = add(&self.webview, source, |result| result.map(drop))?;
        self.registrations.track(registration);
        Ok(())
    }

    pub fn fill(&self, slot: &Slot, source: &str) -> Result<()> {
        self.registrations
            .track(slot.replace(&self.webview, source)?);
        Ok(())
    }
}
