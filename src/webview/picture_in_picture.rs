use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
use windows::core::{HSTRING, Result};

use super::{
    WebView,
    native::{Native, report},
};

pub(super) const SCRIPT: &str = include_str!("picture_in_picture.js");

impl Native {
    fn picture_in_picture(&self, action: &'static str) -> Result<()> {
        let parameters = serde_json::json!({
            "expression": format!("({SCRIPT})(0, 0, '{action}')"),
            "userGesture": action == "float",
            "awaitPromise": true,
            "returnByValue": true,
        });
        let completed = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
            move |result, response| {
                if let Err(error) = result {
                    eprintln!("magpie: picture-in-picture {action} failed: {error}");
                    return Ok(());
                }
                match serde_json::from_str::<serde_json::Value>(&response) {
                    Ok(reply) if reply["result"]["value"].is_boolean() => {}
                    Ok(reply) => eprintln!(
                        "magpie: picture-in-picture {action} failed: {}",
                        reply["exceptionDetails"]["exception"]["description"]
                    ),
                    Err(error) => eprintln!("magpie: invalid picture-in-picture response: {error}"),
                }
                Ok(())
            },
        ));
        unsafe {
            self.webview.CallDevToolsProtocolMethod(
                &HSTRING::from("Runtime.evaluate"),
                &HSTRING::from(parameters.to_string()),
                &completed,
            )
        }
    }
}

impl WebView {
    pub fn float_video(&mut self) {
        if let Some(native) = &self.native {
            self.auto_pip = true;
            report(native.picture_in_picture("float"));
        }
    }

    pub fn dock_video(&mut self) {
        if std::mem::take(&mut self.auto_pip)
            && let Some(native) = &self.native
        {
            report(native.picture_in_picture("dock"));
        }
    }
}
