use gpui::{KeyBinding, actions};

actions!(passwords, [Submit]);

pub const CONTEXT: &str = "Passwords";

pub fn bindings() -> Vec<KeyBinding> {
    vec![KeyBinding::new("enter", Submit, Some(CONTEXT))]
}
