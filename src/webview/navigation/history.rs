use std::{cell::Cell, rc::Rc};

use gpui::Context;
use serde::Deserialize;
use webview2_com::{
    CallDevToolsProtocolMethodCompletedHandler, Microsoft::Web::WebView2::Win32::ICoreWebView2,
};
use windows::core::w;

use crate::{
    storage::session::Direction,
    webview::{
        WebView,
        native::report,
        signal::{History, Signal, Signals},
    },
};

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct Entry {
    id: i32,
    title: String,
    url: String,
}

#[derive(Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Stack {
    current_index: usize,
    entries: Vec<Entry>,
}

impl Entry {
    fn label(&self) -> &str {
        if self.title.trim().is_empty() {
            &self.url
        } else {
            &self.title
        }
    }
}

impl Stack {
    fn targets(&self, direction: Direction) -> impl Iterator<Item = (i32, &str)> {
        let index = self.current_index;
        let valid = index < self.entries.len();
        let back = self
            .entries
            .get(..index)
            .filter(|_| direction == Direction::Backward && valid);
        let forward = self
            .entries
            .get(index.saturating_add(1)..)
            .filter(|_| direction == Direction::Forward);
        back.unwrap_or_default()
            .iter()
            .rev()
            .chain(forward.unwrap_or_default())
            .map(|entry| (entry.id, entry.label()))
    }

    fn jump(&self, id: i32) -> Option<serde_json::Value> {
        let current = self.entries.get(self.current_index)?;
        if current.id == id || !self.entries.iter().any(|entry| entry.id == id) {
            return None;
        }
        Some(serde_json::json!({"entryId": id}))
    }
}

pub(super) fn refresh(
    webview: &ICoreWebView2,
    state: History,
    signals: Signals,
    revision: Rc<Cell<u64>>,
) {
    let request = revision.get();
    let back = state.back;
    let forward = state.forward;
    let reply = signals.clone();
    let completed =
        CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, json| {
            if request == revision.get() {
                let stack = result
                    .ok()
                    .and_then(|_| serde_json::from_str(&json).ok())
                    .unwrap_or_default();
                reply.send(Signal::History(History {
                    back,
                    forward,
                    stack,
                }));
            }
            Ok(())
        }));
    let started = unsafe {
        webview.CallDevToolsProtocolMethod(w!("Page.getNavigationHistory"), w!("{}"), &completed)
    };
    if started.is_err() {
        signals.send(Signal::History(state));
    }
}

impl WebView {
    pub(crate) fn history_targets(
        &self,
        direction: Direction,
    ) -> impl Iterator<Item = (i32, &str)> {
        self.history.stack.targets(direction)
    }

    pub(crate) fn jump_to(&self, id: i32, cx: &mut Context<Self>) {
        let Some(native) = &self.native else { return };
        let Some(parameters) = self.history.stack.jump(id) else {
            return;
        };
        let jump = native.call_devtools("Page.navigateToHistoryEntry", &parameters);
        cx.spawn(async move |_, _| report(jump.await)).detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::{Backward, Forward};

    #[test]
    fn history_follows_native_push_back_forward_jump_and_truncation() {
        let snapshot = |index: usize, ids: &[i32]| {
            let entries: Vec<_> = ids
                .iter()
                .map(|id| serde_json::json!({"id":id, "title":"", "url":"https://same.example/"}))
                .collect();
            serde_json::from_value::<Stack>(
                serde_json::json!({"currentIndex":index, "entries":entries}),
            )
            .unwrap()
        };
        let targets = |stack: Stack, direction| {
            stack
                .targets(direction)
                .map(|(id, _)| id)
                .collect::<Vec<_>>()
        };
        let pushed = snapshot(2, &[3, 8, 9]);
        assert_eq!(pushed.jump(3), Some(serde_json::json!({"entryId":3})));
        assert_eq!(pushed.jump(9), None);
        assert_eq!(
            pushed.targets(Backward).next(),
            Some((8, "https://same.example/"))
        );
        assert_eq!(snapshot(1, &[3, 12]).jump(9), None);
        assert!(targets(snapshot(0, &[3]), Backward).is_empty());
        assert_eq!(targets(snapshot(2, &[3, 8, 9]), Backward), [8, 3]);
        assert_eq!(targets(snapshot(1, &[3, 8, 9]), Forward), [9]);
        assert!(targets(snapshot(2, &[3, 8, 9]), Forward).is_empty());
        assert_eq!(targets(snapshot(0, &[3, 8, 9]), Forward), [8, 9]);
        assert_eq!(targets(snapshot(1, &[3, 12]), Backward), [3]);
        assert!(targets(snapshot(1, &[3, 12]), Forward).is_empty());
    }
}
