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

pub struct Ticket(u64);

pub struct Latest<T> {
    generation: u64,
    current: Option<T>,
}

#[derive(Default)]
pub struct Slot(Rc<RefCell<Latest<String>>>);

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

impl<T> Default for Latest<T> {
    fn default() -> Self {
        Self {
            generation: 0,
            current: None,
        }
    }
}

impl<T> Latest<T> {
    pub fn clear(&mut self) -> Option<T> {
        self.generation += 1;
        self.current.take()
    }

    pub fn ticket(&self) -> Ticket {
        Ticket(self.generation)
    }

    pub fn settle(&mut self, ticket: Ticket, value: T) -> Option<T> {
        if ticket.0 != self.generation {
            return Some(value);
        }
        self.current = Some(value);
        None
    }
}

fn remove_stale(webview: &ICoreWebView2, stale: Option<String>) -> Result<()> {
    match stale {
        Some(id) => remove(webview, &id),
        None => Ok(()),
    }
}

impl Slot {
    pub fn clear(&self, webview: &ICoreWebView2) -> Result<()> {
        let stale = self.0.borrow_mut().clear();
        remove_stale(webview, stale)
    }

    pub fn replace(&self, webview: &ICoreWebView2, source: &str) -> Result<Registration> {
        self.clear(webview)?;
        let ticket = self.0.borrow().ticket();
        let slot = Rc::clone(&self.0);
        let owner = webview.clone();
        add(webview, source, move |result| {
            let superseded = slot.borrow_mut().settle(ticket, result?);
            remove_stale(&owner, superseded)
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
