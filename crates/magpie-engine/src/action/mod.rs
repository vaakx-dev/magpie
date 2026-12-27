mod binding;
mod layout;
mod preset;

pub use binding::{Binding, BindingError, Context, Gesture, Modifier, Trigger, validate_bindings};
pub use layout::{Layout, LayoutError, Projection, Slot};
pub use preset::Preset;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Desktop,
    Android { toolbar_available_dp: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platforms {
    Desktop,
    Android,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    Toolbar,
    BurgerMenu,
    QuickBar,
    ContextMenu,
    CommandBar,
    Keybind,
    Gesture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presentation {
    InstantTile,
    InlineRow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionSpec {
    pub id: &'static str,
    pub label_key: &'static str,
    pub icon_key: &'static str,
    pub platforms: Platforms,
    pub surfaces: &'static [Surface],
    pub presentation: Presentation,
}

impl ActionSpec {
    pub fn supports(self, host: Host, surface: Surface) -> bool {
        matches!(
            (self.platforms, host),
            (Platforms::Both, _)
                | (Platforms::Desktop, Host::Desktop)
                | (Platforms::Android, Host::Android { .. })
        ) && self.surfaces.contains(&surface)
    }
}

macro_rules! catalog {
    ($($name:ident $id:literal $label:literal $icon:literal $platform:ident $kind:ident [$($surface:ident),+];)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum ActionId { $($name,)+ }

        impl ActionId {
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            pub fn parse(id: &str) -> Option<Self> {
                match id {
                    $($id => Some(Self::$name),)+
                    _ => None,
                }
            }

            pub const fn spec(self) -> ActionSpec {
                match self {
                    $(Self::$name => ActionSpec {
                        id: $id,
                        label_key: concat!("action.", $label),
                        icon_key: $icon,
                        platforms: Platforms::$platform,
                        presentation: Presentation::$kind,
                        surfaces: &[$(Surface::$surface),+],
                    },)+
                }
            }
        }
    };
}

catalog! {
    Back "nav.back" "back" "arrow-left" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Keybind, Gesture];
    Forward "nav.forward" "forward" "arrow-right" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Keybind, Gesture];
    Reload "nav.reload" "reload" "refresh" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Keybind, Gesture];
    Home "nav.home" "home" "home" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    Menu "nav.menu" "menu" "menu" Both InstantTile [Toolbar, CommandBar, Keybind, Gesture];
    Tabs "tab.show" "tabs" "tabs" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    NewTab "tab.new" "new_tab" "plus" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    PrivateTab "tab.private" "private_tab" "mask" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    CloseTab "tab.close" "close_tab" "close" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Keybind, Gesture];
    PinTab "tab.pin" "pin_tab" "pin" Both InstantTile [BurgerMenu, ContextMenu, CommandBar, Keybind];
    MoveTab "tab.move" "move_tab" "move" Both InlineRow [BurgerMenu, ContextMenu, CommandBar];
    ArchiveToday "tab.archive_today" "archive_today" "archive" Both InstantTile [BurgerMenu, ContextMenu, CommandBar, Keybind];
    CopyUrl "page.copy_url" "copy_url" "link" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Keybind, Gesture];
    Share "page.share" "share" "share" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Gesture];
    OpenInApp "page.open_in_app" "open_in_app" "external" Android InstantTile [Toolbar, BurgerMenu, ContextMenu, Gesture];
    Reader "page.reader" "reader" "book" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    Boost "page.boost" "boost" "brush" Both InstantTile [BurgerMenu, ContextMenu, CommandBar, Keybind];
    Find "page.find" "find" "search" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    Favorite "page.favorite" "favorite" "star" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Keybind, Gesture];
    TextSize "page.text_size" "text_size" "text-size" Both InlineRow [BurgerMenu];
    AddTo "page.add_to" "add_to" "folder-plus" Both InlineRow [BurgerMenu, ContextMenu];
    Bookmarks "library.bookmarks" "bookmarks" "bookmark" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    History "library.history" "history" "history" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    Downloads "library.downloads" "downloads" "download" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind, Gesture];
    Passwords "library.passwords" "passwords" "key" Both InstantTile [BurgerMenu, CommandBar];
    Split "view.split" "split" "columns" Both InstantTile [Toolbar, BurgerMenu, ContextMenu, CommandBar, Keybind, Gesture];
    PictureInPicture "view.pip" "pip" "pip" Both InstantTile [Toolbar, BurgerMenu, ContextMenu, CommandBar, Keybind];
    Sidebar "view.sidebar" "sidebar" "sidebar" Desktop InstantTile [Toolbar, BurgerMenu, CommandBar, Keybind];
    Shield "shield.toggle" "shield" "shield" Both InstantTile [Toolbar, BurgerMenu, QuickBar, ContextMenu, CommandBar, Keybind];
    Settings "settings.open" "settings" "settings" Both InstantTile [Toolbar, BurgerMenu, QuickBar, CommandBar, Keybind];
    Customize "settings.customize" "customize" "sliders" Both InstantTile [BurgerMenu, CommandBar, Keybind];
    ReportError "settings.report_error" "report_error" "bug" Both InstantTile [BurgerMenu, CommandBar, Gesture];
}
