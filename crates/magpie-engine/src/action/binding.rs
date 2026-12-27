use std::collections::{BTreeSet, HashSet};

use super::{ActionId, Host, Surface};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Context {
    Browser,
    Page,
    Tab,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    SwipeLeft,
    SwipeRight,
    SwipeUp,
    SwipeDown,
    DoubleTap,
    LongPress,
    Shake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
    Meta,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Trigger {
    Key {
        modifiers: BTreeSet<Modifier>,
        key: String,
    },
    Gesture(Gesture),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub context: Context,
    pub trigger: Trigger,
    pub action: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingError {
    InvalidKey,
    ReservedShake,
    Conflict(Context, Trigger),
    Unsupported(ActionId, Surface),
}

pub fn validate_bindings(host: Host, bindings: &[Binding]) -> Result<(), BindingError> {
    let mut occupied = HashSet::new();
    for binding in bindings {
        let mut trigger = binding.trigger.clone();
        let action = ActionId::parse(&binding.action);
        let mut context = binding.context;
        let surface = match &mut trigger {
            Trigger::Key { key, .. } => {
                if key.trim().is_empty() || key.trim() != key {
                    return Err(BindingError::InvalidKey);
                }
                key.make_ascii_uppercase();
                Surface::Keybind
            }
            Trigger::Gesture(Gesture::Shake) => {
                if !matches!(host, Host::Android { .. }) || action != Some(ActionId::ReportError) {
                    return Err(BindingError::ReservedShake);
                }
                context = Context::Browser;
                Surface::Gesture
            }
            Trigger::Gesture(_) => Surface::Gesture,
        };
        if let Some(action) = action
            && !action.spec().supports(host, surface)
        {
            return Err(BindingError::Unsupported(action, surface));
        }
        if !occupied.insert((context, trigger.clone())) {
            return Err(BindingError::Conflict(context, trigger));
        }
    }
    Ok(())
}
