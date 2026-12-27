use super::{ActionId, Host, Layout, LayoutError, Slot, Surface};
use ActionId::*;
use Surface::{BurgerMenu, QuickBar, Toolbar};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Magpie,
    Minimal,
    Power,
    Classic,
    Zen,
}

impl Preset {
    fn groups(self, host: Host) -> [(Surface, &'static [ActionId]); 3] {
        match self {
            Self::Magpie => [
                (Toolbar, &[NewTab, Reader, Tabs, Menu]),
                (
                    QuickBar,
                    match host {
                        Host::Android { .. } => &[Back, CopyUrl, Reload, Shield],
                        Host::Desktop => &[Back, Reload, Shield],
                    },
                ),
                (
                    BurgerMenu,
                    match host {
                        Host::Android { .. } => {
                            &[Share, Find, TextSize, AddTo, Bookmarks, Settings, Customize]
                        }
                        Host::Desktop => &[
                            CopyUrl, Share, Find, TextSize, AddTo, Bookmarks, Settings, Customize,
                        ],
                    },
                ),
            ],
            Self::Minimal => [
                (Toolbar, &[Tabs, Menu]),
                (QuickBar, &[Back, Reload, Share]),
                (
                    BurgerMenu,
                    &[NewTab, PrivateTab, Find, Bookmarks, Settings, Customize],
                ),
            ],
            Self::Power => [
                (Toolbar, &[NewTab, Shield, Tabs, Menu]),
                (QuickBar, &[Back, Forward, Reload, Share, Favorite, Find]),
                (
                    BurgerMenu,
                    &[
                        PrivateTab,
                        PinTab,
                        MoveTab,
                        ArchiveToday,
                        CopyUrl,
                        Reader,
                        TextSize,
                        AddTo,
                        Boost,
                        Split,
                        PictureInPicture,
                        Bookmarks,
                        History,
                        Downloads,
                        Passwords,
                        Settings,
                        Customize,
                    ],
                ),
            ],
            Self::Classic => [
                (Toolbar, &[Home, Tabs, Menu]),
                (QuickBar, &[Back, Forward, Reload, Favorite, Share]),
                (
                    BurgerMenu,
                    &[
                        NewTab, PrivateTab, Find, CopyUrl, Reader, TextSize, AddTo, Shield,
                        Bookmarks, History, Downloads, Passwords, Settings, Customize,
                    ],
                ),
            ],
            Self::Zen => [
                (Toolbar, &[Menu]),
                (QuickBar, &[Tabs, NewTab, Reader]),
                (BurgerMenu, &[Back, Reload, Find, Settings, Customize]),
            ],
        }
    }

    pub fn layout(self, host: Host) -> Result<Layout, LayoutError> {
        let slots = self
            .groups(host)
            .into_iter()
            .flat_map(|(surface, actions)| {
                actions.iter().map(move |action| Slot {
                    id: format!("default.{}", action.spec().id),
                    surface,
                    action: action.spec().id.to_owned(),
                })
            })
            .collect();
        Layout::validate(host, slots)
    }
}
