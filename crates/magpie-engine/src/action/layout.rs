use std::collections::HashSet;

use super::{ActionId, Host, Presentation, Surface};
use Surface::{BurgerMenu, QuickBar, Toolbar};

const MIN_TARGET_DP: u16 = 48;
const MAX_TOOLBAR_ACTIONS: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub id: String,
    pub surface: Surface,
    pub action: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    DuplicateSlot(String),
    DuplicateAction(String),
    InvalidSurface(Surface),
    Unsupported(ActionId, Surface),
    MissingRoute(ActionId),
    MissingAction(ActionId),
    ToolbarFull { capacity: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    slots: Vec<Slot>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Projection {
    pub toolbar: Vec<ActionId>,
    pub quick_bar: Vec<ActionId>,
    pub compact_grid: Vec<ActionId>,
    pub inline_rows: Vec<ActionId>,
}

fn capacity(host: Host) -> usize {
    match host {
        Host::Desktop => usize::MAX,
        Host::Android {
            toolbar_available_dp,
        } => usize::from(toolbar_available_dp / MIN_TARGET_DP).min(MAX_TOOLBAR_ACTIONS),
    }
}

fn check_surface(surface: Surface) -> Result<(), LayoutError> {
    match surface {
        Toolbar | QuickBar | BurgerMenu => Ok(()),
        _ => Err(LayoutError::InvalidSurface(surface)),
    }
}

impl Layout {
    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }

    pub fn validate(host: Host, slots: Vec<Slot>) -> Result<Self, LayoutError> {
        let mut ids = HashSet::new();
        let mut actions = HashSet::new();
        let mut toolbar_count = 0;
        for slot in &slots {
            check_surface(slot.surface)?;
            if !ids.insert(&slot.id) {
                return Err(LayoutError::DuplicateSlot(slot.id.clone()));
            }
            if !actions.insert(slot.action.as_str()) {
                return Err(LayoutError::DuplicateAction(slot.action.clone()));
            }
            let Some(action) = ActionId::parse(&slot.action) else {
                continue;
            };
            if !action.spec().supports(host, slot.surface) {
                return Err(LayoutError::Unsupported(action, slot.surface));
            }
            if slot.surface == Toolbar {
                toolbar_count += 1;
            }
        }
        for route in [ActionId::Tabs, ActionId::Menu, ActionId::Customize] {
            if !actions.contains(route.spec().id) {
                return Err(LayoutError::MissingRoute(route));
            }
        }
        let capacity = capacity(host);
        if toolbar_count > capacity {
            return Err(LayoutError::ToolbarFull { capacity });
        }
        Ok(Self { slots })
    }

    pub fn transfer(
        &mut self,
        host: Host,
        action: ActionId,
        destination: Surface,
        after: Option<&str>,
    ) -> Result<(), LayoutError> {
        let mut slots = self.slots.clone();
        let index = slots
            .iter()
            .position(|slot| slot.action == action.spec().id)
            .ok_or(LayoutError::MissingAction(action))?;
        let mut moved = slots.remove(index);
        moved.surface = destination;
        let position = match after {
            None => 0,
            Some(anchor) => slots
                .iter()
                .position(|slot| slot.surface == destination && slot.id == anchor)
                .map_or(slots.len(), |index| index + 1),
        };
        slots.insert(position, moved);
        *self = Self::validate(host, slots)?;
        Ok(())
    }

    pub fn project(&self, host: Host) -> Result<Projection, LayoutError> {
        let capacity = capacity(host);
        if capacity == 0 {
            return Err(LayoutError::ToolbarFull { capacity });
        }
        let mut projection = Projection::default();
        let mut optional_slots = capacity - 1;
        for slot in &self.slots {
            let Some(action) = ActionId::parse(&slot.action) else {
                continue;
            };
            let spec = action.spec();
            if !spec.supports(host, slot.surface) {
                continue;
            }
            match slot.surface {
                Toolbar if action == ActionId::Menu => projection.toolbar.push(action),
                Toolbar if optional_slots > 0 => {
                    optional_slots -= 1;
                    projection.toolbar.push(action);
                }
                QuickBar => projection.quick_bar.push(action),
                _ => match spec.presentation {
                    Presentation::InstantTile => projection.compact_grid.push(action),
                    Presentation::InlineRow => projection.inline_rows.push(action),
                },
            }
        }
        Ok(projection)
    }
}
