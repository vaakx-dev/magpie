use super::*;

impl Browser {
    fn pin_entry(&self, id: TabId, section: Section) -> Entry {
        let (label, target) = match section {
            Section::Pinned => (self.text(Text::UnpinTab), Section::Today),
            Section::Today => (self.text(Text::PinTab), Section::Pinned),
        };
        entry(Icon::Pin, label, Action::Move(id, target))
    }

    fn favorite_entry(&self, id: TabId, favorited: bool) -> Entry {
        let label = match favorited {
            true => self.text(Text::RemoveFromFavorites),
            false => self.text(Text::AddToFavorites),
        };
        entry(Icon::Star, label, Action::ToggleFavorite(id))
    }

    fn sound_entry(&self, id: TabId, muted: bool) -> Entry {
        let (icon, label) = match muted {
            true => (Icon::Volume, self.text(Text::UnmuteTab)),
            false => (Icon::VolumeMuted, self.text(Text::MuteTab)),
        };
        entry(icon, label, Action::ToggleSound(id))
    }

    fn split_entry(&self, action: Action) -> Entry {
        entry(Icon::Columns2, self.text(Text::OpenInSplitView), action)
    }

    fn copy_entry(&self, url: &str) -> Entry {
        entry(
            Icon::Link,
            self.text(Text::CopyUrl),
            Action::Copy(url.to_owned()),
        )
    }

    fn clean_copy_entry(&self, url: &str) -> Option<Entry> {
        let parsed = Url::parse(url).ok()?;
        let clean = tracking::stripped(&parsed)?;
        Some(entry(
            Icon::Shield,
            self.text(Text::CopyCleanUrl),
            Action::Copy(clean.to_string()),
        ))
    }
    fn split_action(&self, id: TabId) -> Option<Action> {
        match self.current().active == Some(id) {
            true => (!self.split_active()).then_some(Action::SplitActive),
            false => self.partner(id).map(Action::Split),
        }
    }

    fn space_entries(&self, item: Item) -> Vec<Entry> {
        let current = self.current().id;
        self.store
            .session
            .spaces
            .iter()
            .filter(|space| space.id != current)
            .map(|space| {
                let action = Action::MoveItemToSpace(item, space.id);
                entry(theme(space).icon, space.name.clone(), action)
            })
            .collect()
    }

    fn space_group(&self, item: Item) -> Group {
        Group {
            heading: Some(self.text(Text::MoveToSpace)),
            rows: self
                .space_entries(item)
                .into_iter()
                .map(MenuRow::Entry)
                .collect(),
        }
    }

    fn tab_close_group(&self, id: TabId, section: Section) -> Group {
        let today = &self.current().today;
        let has_others = today.iter().any(|tab| tab.id != id);
        let has_below = section == Section::Today
            && today
                .iter()
                .position(|tab| tab.id == id)
                .is_some_and(|index| index + 1 < today.len());
        let primary = entry(Icon::X, self.text(Text::CloseTab), Action::Close(id));
        let children: Vec<Entry> = [
            has_others.then(|| {
                entry(
                    Icon::X,
                    self.text(Text::CloseOtherTabs),
                    Action::CloseOthers(id),
                )
            }),
            has_below.then(|| {
                entry(
                    Icon::X,
                    self.text(Text::CloseTabsBelow),
                    Action::CloseBelow(id),
                )
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        let row = match children.is_empty() {
            true => MenuRow::Entry(primary),
            false => MenuRow::Split(SplitRow {
                kind: Dropdown::CloseTab,
                primary,
                children,
            }),
        };
        rows_group(vec![row])
    }

    fn play_later_entry(&self, url: &str, title: &str) -> Option<Entry> {
        let link = self.store.play_later_link(url, title)?;
        Some(entry(
            Icon::Timer,
            "Save to Play Later",
            Action::SaveLater(link),
        ))
    }

    fn tab_groups(&self, id: TabId, cx: &App) -> Vec<Group> {
        let space = self.current();
        let (Some(tab), Some(section)) = (space.tab(id), space.section(id)) else {
            return Vec::new();
        };
        let favorited = self.store.session.favorite_index(id).is_some();
        let arrange = [
            Some(MenuRow::Entry(entry(
                Icon::RotateCw,
                self.text(Text::ReloadTab),
                Action::ReloadTab(id),
            ))),
            tab.return_url().map(|_| {
                MenuRow::Entry(entry(
                    Icon::Home,
                    "Return to Pinned URL",
                    Action::ReturnToPin(id),
                ))
            }),
            Some(MenuRow::Entry(self.pin_entry(id, section))),
            Some(MenuRow::Entry(self.favorite_entry(id, favorited))),
            self.play_later_entry(tab.url(), tab.title())
                .map(MenuRow::Entry),
            Some(MenuRow::Entry(entry(
                Icon::Copy,
                self.text(Text::DuplicateTab),
                Action::Duplicate(id),
            ))),
            self.split_action(id)
                .map(|action| MenuRow::Entry(self.split_entry(action))),
            Some(MenuRow::Volume(id)),
            Some(MenuRow::Entry(Self::keep_loaded_entry(tab))),
            self.can_sleep(id, cx).then(|| {
                MenuRow::Entry(entry(
                    Icon::Moon,
                    self.text(Text::SleepTab),
                    Action::SleepTab(id),
                ))
            }),
        ];
        let move_to_space = self.space_entries(Item::Tab(id));
        let space_row = (!move_to_space.is_empty()).then(|| {
            rows_group(vec![MenuRow::Dropdown(DropdownRow {
                kind: Dropdown::MoveToSpace,
                icon: Icon::Layers,
                label: self.text(Text::MoveToSpace).into(),
                children: move_to_space,
            })])
        });
        let copy_row = rows_group(vec![MenuRow::Split(SplitRow {
            kind: Dropdown::CopyUrl,
            primary: self.copy_entry(tab.url()),
            children: vec![entry(
                Icon::Shield,
                self.text(Text::CopyCleanUrl),
                Action::Copy(clean_url(tab.url())),
            )],
        })]);
        let mut groups = vec![rows_group(arrange.into_iter().flatten().collect())];
        if let Some(space_row) = space_row {
            groups.push(space_row);
        }
        groups.push(copy_row);
        groups.push(self.tab_close_group(id, section));
        groups
    }

    fn keep_loaded_entry(tab: &session::Tab) -> Entry {
        let (icon, label) = if tab.keep_loaded {
            (Icon::LockOpen, "Allow Tab to Sleep")
        } else {
            (Icon::Lock, "Keep Loaded")
        };
        entry(icon, label, Action::ToggleKeepLoaded(tab.id))
    }

    fn favorite_groups(&self, index: usize) -> Vec<Group> {
        let Some(tab) = self.store.session.active_favorites().get(index) else {
            return Vec::new();
        };
        let page = session::Pane {
            url: tab.root_url().to_owned(),
            title: tab.title().to_owned(),
        };
        let primary = [
            tab.return_url().map(|_| {
                entry(
                    Icon::Home,
                    "Return to Favorite URL",
                    Action::ReturnToPin(tab.id),
                )
            }),
            Some(entry(
                Icon::SquarePlus,
                self.text(Text::OpenInNewTab),
                Action::OpenFavorite(index),
            )),
            Some(self.split_entry(Action::Split(Partner::Page(page)))),
            Some(Self::keep_loaded_entry(tab)),
            Some(self.copy_entry(tab.root_url())),
            self.clean_copy_entry(tab.root_url()),
        ];
        vec![
            group(primary.into_iter().flatten().collect()),
            group(vec![
                entry(
                    Icon::Pencil,
                    self.text(Text::EditBookmark),
                    Action::EditFavorite(index),
                ),
                entry(
                    Icon::Star,
                    self.text(Text::RemoveFromFavorites),
                    Action::RemoveFavorite(index),
                ),
            ]),
        ]
    }

    fn folder_groups(&self, id: FolderId) -> Vec<Group> {
        let Some(folder) = self.current().folder(id) else {
            return Vec::new();
        };
        let (icon, label) = match folder.collapsed {
            true => (Icon::FolderOpen, self.text(Text::ExpandFolder)),
            false => (Icon::Folder, self.text(Text::CollapseFolder)),
        };
        vec![
            group(vec![
                entry(icon, label, Action::ToggleFolder(id)),
                entry(
                    Icon::Pencil,
                    self.text(Text::RenameFolder),
                    Action::RenameFolder(id),
                ),
            ]),
            self.space_group(Item::Folder(id)),
            group(vec![entry(
                Icon::Trash,
                self.text(Text::DeleteFolder),
                Action::DeleteFolder(id),
            )]),
        ]
    }

    fn space_theme_group(&self, space: &Space) -> Group {
        let rows = THEMES
            .iter()
            .map(|item| {
                let icon = match item.name == space.theme {
                    true => Icon::Check,
                    false => item.icon,
                };
                MenuRow::Entry(entry(
                    icon,
                    item.name,
                    Action::RethemeSpace(space.id, item.name),
                ))
            })
            .collect();
        Group {
            heading: Some(self.text(Text::SpaceIcon)),
            rows,
        }
    }

    fn profile_group(&self, space: &Space) -> Group {
        let rows = self
            .named_profiles()
            .into_iter()
            .map(|profile| {
                let icon = match profile.id == space.profile {
                    true => Icon::Check,
                    false => Icon::User,
                };
                let label = profile.name().to_owned();
                MenuRow::Entry(entry(
                    icon,
                    label,
                    Action::AssignProfile(space.id, profile.id),
                ))
            })
            .collect();
        Group {
            heading: Some(self.text(Text::Profile)),
            rows,
        }
    }

    fn space_groups(&self, id: SpaceId) -> Vec<Group> {
        let Some(index) = self
            .store
            .session
            .spaces
            .iter()
            .position(|space| space.id == id)
        else {
            return Vec::new();
        };
        let space = &self.store.session.spaces[index];
        let count = self.store.session.spaces.len();
        let private = self.store.role().private();
        let can_archive = self.current().id == id && !space.today.is_empty();
        let actions = [
            Some(entry(
                Icon::Plus,
                self.text(Text::NewTab),
                Action::NewTabInSpace(id),
            )),
            Some(entry(
                Icon::Pencil,
                self.text(Text::RenameSpace),
                Action::RenameSpace(id),
            )),
            (index > 0).then(|| {
                entry(
                    Icon::ChevronLeft,
                    self.text(Text::MoveSpaceLeft),
                    Action::MoveSpace(id, Direction::Backward),
                )
            }),
            (index + 1 < count).then(|| {
                entry(
                    Icon::ChevronRight,
                    self.text(Text::MoveSpaceRight),
                    Action::MoveSpace(id, Direction::Forward),
                )
            }),
            (!private).then(|| entry(Icon::Layers, self.text(Text::NewSpace), Action::NewSpace)),
            can_archive.then(|| {
                entry(
                    Icon::Archive,
                    self.text(Text::ArchiveTodaysTabs),
                    Action::ArchiveToday,
                )
            }),
        ];
        let mut groups = vec![
            group(actions.into_iter().flatten().collect()),
            Group {
                heading: Some(self.text(Text::Theme)),
                rows: vec![MenuRow::Theme(id, space.color_theme)],
            },
            self.space_theme_group(space),
        ];
        if !private {
            groups.push(self.profile_group(space));
            groups.push(group(vec![entry(
                Icon::Settings,
                self.text(Text::ManageProfiles),
                Action::ManageProfiles,
            )]));
        }
        if count > 1 {
            groups.push(group(vec![entry(
                Icon::Trash,
                self.text(Text::DeleteSpace),
                Action::DeleteSpace(id),
            )]));
        }
        groups
    }

    fn address_bar_groups(&self, cx: &App) -> Vec<Group> {
        let clip = clipboard_text(cx);
        if let Some(field) = self.address_field() {
            let field = field.read(cx);
            let selected = field.has_selection();
            let edit = [
                selected.then(|| entry(Icon::Copy, self.text(Text::Cut), Action::AddressCut)),
                selected.then(|| entry(Icon::Copy, self.text(Text::Copy), Action::AddressCopy)),
                clip.as_ref().map(|_| {
                    entry(
                        Icon::Clipboard,
                        self.text(Text::Paste),
                        Action::AddressPaste,
                    )
                }),
                clip.map(|text| {
                    entry(
                        Icon::ArrowRight,
                        self.text(Text::PasteAndGo),
                        Action::PasteAndGo(text),
                    )
                }),
            ];
            let select = (!field.is_empty()).then(|| {
                entry(
                    Icon::Check,
                    self.text(Text::SelectAll),
                    Action::AddressSelectAll,
                )
            });
            return vec![
                group(edit.into_iter().flatten().collect()),
                group(select.into_iter().collect()),
            ];
        }
        let url = self
            .active_view()
            .and_then(|view| view.read(cx).url().map(Url::to_string));
        let address = [
            url.as_deref().map(|url| self.copy_entry(url)),
            url.as_deref().and_then(|url| self.clean_copy_entry(url)),
            clip.map(|text| {
                entry(
                    Icon::ArrowRight,
                    self.text(Text::PasteAndGo),
                    Action::PasteAndGo(text),
                )
            }),
            Some(entry(
                Icon::Pencil,
                self.text(Text::EditAddress),
                Action::AddressEdit,
            )),
        ];
        let page = match url.is_some() {
            true => vec![
                entry(
                    Icon::RotateCw,
                    self.text(Text::Reload),
                    Action::ReloadActive,
                ),
                entry(
                    Icon::RotateCw,
                    self.text(Text::HardReload),
                    Action::HardReloadActive,
                ),
            ],
            false => Vec::new(),
        };
        vec![group(address.into_iter().flatten().collect()), group(page)]
    }

    fn navigation_groups(&self, cx: &App) -> Vec<Group> {
        let view = self.active_view().map(|view| view.read(cx));
        let back = view.is_some_and(|view| view.can_go_back());
        let forward = view.is_some_and(|view| view.can_go_forward());
        let has_page = view.is_some_and(|view| view.url().is_some());
        let nav = [
            back.then(|| entry(Icon::ArrowLeft, self.text(Text::Back), Action::GoBack)),
            forward.then(|| {
                entry(
                    Icon::ArrowRight,
                    self.text(Text::Forward),
                    Action::GoForward,
                )
            }),
            has_page.then(|| {
                entry(
                    Icon::RotateCw,
                    self.text(Text::Reload),
                    Action::ReloadActive,
                )
            }),
            has_page.then(|| {
                entry(
                    Icon::RotateCw,
                    self.text(Text::HardReload),
                    Action::HardReloadActive,
                )
            }),
            self.current().active.map(|id| {
                entry(
                    Icon::Copy,
                    self.text(Text::DuplicateTab),
                    Action::Duplicate(id),
                )
            }),
        ];
        vec![
            group(nav.into_iter().flatten().collect()),
            group(vec![entry(
                Icon::History,
                self.text(Text::History),
                Action::ShowHistory,
            )]),
        ]
    }

    fn media_groups(&self, tab: TabId, cx: &App) -> Vec<Group> {
        let Some(playback) = self.media_playback(tab, cx) else {
            return Vec::new();
        };
        let (play_icon, play_label) = match playback {
            Playback::Playing => (Icon::Pause, self.text(Text::Pause)),
            Playback::Paused => (Icon::Play, self.text(Text::Play)),
        };
        let controls = [
            Some(entry(
                Icon::ExternalLink,
                self.text(Text::FocusPlayingTab),
                Action::FocusTab(tab),
            )),
            Some(entry(
                play_icon,
                play_label,
                Action::MediaControl(tab, Control::Toggle),
            )),
            Some(entry(
                Icon::SkipBack,
                self.text(Text::PreviousTrack),
                Action::MediaControl(tab, Control::Previous),
            )),
            Some(entry(
                Icon::SkipForward,
                self.text(Text::NextTrack),
                Action::MediaControl(tab, Control::Next),
            )),
            self.muted(tab, cx)
                .map(|muted| self.sound_entry(tab, muted)),
        ];
        let url = self.media_url(tab, cx);
        let extra = [
            url.as_deref().map(|url| self.copy_entry(url)),
            url.as_deref().and_then(|url| {
                let tab = self.store.session.tab(tab)?;
                self.play_later_entry(url, tab.title())
            }),
            (playback == Playback::Paused).then(|| {
                entry(
                    Icon::X,
                    self.text(Text::DismissPlayer),
                    Action::DismissMedia,
                )
            }),
        ];
        vec![
            group(controls.into_iter().flatten().collect()),
            group(extra.into_iter().flatten().collect()),
        ]
    }

    fn sidebar_groups(&self) -> Vec<Group> {
        let private = self.store.role().private();
        let has_today = !self.current().today.is_empty();
        let tabs = [
            Some(entry(Icon::Plus, self.text(Text::NewTab), Action::NewTab)),
            (!self.closed.is_empty()).then(|| {
                entry(
                    Icon::History,
                    self.text(Text::ReopenClosedTab),
                    Action::ReopenClosed,
                )
            }),
            (!private).then(|| entry(Icon::Layers, self.text(Text::NewSpace), Action::NewSpace)),
            has_today.then(|| {
                entry(
                    Icon::Archive,
                    self.text(Text::ArchiveTodaysTabs),
                    Action::ArchiveToday,
                )
            }),
        ];
        vec![
            group(tabs.into_iter().flatten().collect()),
            group(vec![entry(
                Icon::PanelLeftClose,
                self.text(Text::HideSidebar),
                Action::ToggleSidebar,
            )]),
        ]
    }

    fn downloads_groups(&self, cx: &App) -> Vec<Group> {
        let finished = self.downloads.read(cx).finished();
        let entries = [
            Some(entry(
                Icon::Download,
                self.text(Text::ShowDownloads),
                Action::ShowDownloads,
            )),
            finished.then(|| {
                entry(
                    Icon::Trash,
                    self.text(Text::ClearFinished),
                    Action::ClearDownloads,
                )
            }),
        ];
        vec![group(entries.into_iter().flatten().collect())]
    }

    pub(super) fn groups(&self, target: Target, cx: &App) -> Vec<Group> {
        let groups = match target {
            Target::Tab(id) => self.tab_groups(id, cx),
            Target::Favorite(index) => self.favorite_groups(index),
            Target::Space(id) => self.space_groups(id),
            Target::Folder(id) => self.folder_groups(id),
            Target::AddressBar => self.address_bar_groups(cx),
            Target::History(direction) => {
                let Some(view) = self.active_view() else {
                    return Vec::new();
                };
                let targets = view.read(cx).history_targets(direction);
                let entries = targets
                    .map(|(id, title)| entry(Icon::History, title.to_owned(), Action::Jump(id)))
                    .collect();
                vec![group(entries)]
            }
            Target::Navigation => self.navigation_groups(cx),
            Target::Media(id) => self.media_groups(id, cx),
            Target::Sidebar => self.sidebar_groups(),
            Target::Downloads => self.downloads_groups(cx),
        };
        groups
            .into_iter()
            .filter(|group| !group.rows.is_empty())
            .collect()
    }
}
