use std::{
    cell::{Cell, Ref, RefCell},
    collections::{BTreeMap, HashMap},
    future::Future,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, Once},
};

use futures::{
    FutureExt,
    channel::oneshot,
    future::{self, LocalBoxFuture, Shared},
};
use gpui::{AnyWindowHandle, App, KeyBinding, Keystroke, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use url::Url;
use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, Microsoft::Web::WebView2::Win32::*,
};
use windows::{
    Win32::{
        Foundation::{E_ABORT, E_POINTER, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::SetFocus,
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, RegisterClassW, WINDOW_EX_STYLE, WM_ERASEBKGND,
                WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN,
            },
        },
    },
    core::{Error, HSTRING, Interface, PCWSTR, Result, w},
};

use super::{
    backdrop,
    memory::{self, FrameId, Memory},
    native::{Container, Native, report},
    profile::Profile,
    scheme,
    script::Registrations,
    signal::Requested,
};
use crate::{
    backdrop::{Backdrop, Backdrops, Surfaces},
    config::{Language, Privacy, Settings, Switch},
    darkmode, reader,
    storage::{
        permissions::{Kind, Origin, Permissions, State},
        profile::ProfileId,
    },
    zoom::{Zoom, Zooms},
};
use magpie_engine::{
    blocker::{Shield, site},
    focus::Focus,
    sponsorblock::{self, Reply, Request},
};

const CONTAINER_CLASS: PCWSTR = w!("MagpieViewport");
const ESCAPE: &str = "escape";

type SharedProfile = Shared<LocalBoxFuture<'static, Result<Rc<Profile>>>>;
type Launch = Shared<LocalBoxFuture<'static, Result<ICoreWebView2Environment10>>>;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Partition {
    Private,
    Quick,
    Profile(ProfileId),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Generation(u64);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Escape {
    #[default]
    Page,
    Shell,
}

#[derive(Clone)]
struct Running {
    generation: Generation,
    launch: Launch,
}

struct Browser {
    folder: PathBuf,
    language: Language,
    running: RefCell<Running>,
}

#[derive(Clone)]
pub struct Environment(Rc<Browser>);

pub(super) struct Created {
    pub native: Native,
    pub environment: ICoreWebView2Environment,
    pub generation: Generation,
}

#[derive(Default)]
struct Profiles {
    generation: Generation,
    anchors: HashMap<Partition, SharedProfile>,
}

pub struct Setup {
    pub environment: Environment,
    pub shield: Arc<Shield>,
    pub shortcuts: Vec<KeyBinding>,
    pub zooms: Rc<RefCell<Zooms>>,
    pub permissions: Rc<RefCell<Permissions>>,
    pub backdrops: Rc<RefCell<Backdrops>>,
    pub browsing: Browsing,
}

pub struct Runtime {
    parent: HWND,
    window: AnyWindowHandle,
    environment: Environment,
    browsing: Browsing,
    profiles: RefCell<Profiles>,
    settings: Rc<RefCell<Settings>>,
    dark_overrides: RefCell<darkmode::Overrides>,
    shield: Arc<Shield>,
    sponsorblock: Arc<sponsorblock::Client>,
    shortcuts: RefCell<Vec<KeyBinding>>,
    escape: Cell<Escape>,
    zooms: Rc<RefCell<Zooms>>,
    permissions: Rc<RefCell<Permissions>>,
    backdrops: Rc<RefCell<Backdrops>>,
}

unsafe extern "system" fn container_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_ERASEBKGND => backdrop::erase(window, wparam),
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

fn instance() -> Result<HINSTANCE> {
    let module = unsafe { GetModuleHandleW(None) }?;
    Ok(module.into())
}

fn register_container_class() {
    static REGISTERED: Once = Once::new();
    REGISTERED.call_once(|| {
        let class = WNDCLASSW {
            lpfnWndProc: Some(container_procedure),
            hInstance: instance().unwrap_or_default(),
            lpszClassName: CONTAINER_CLASS,
            ..WNDCLASSW::default()
        };
        unsafe { RegisterClassW(&class) };
    });
}

pub fn window_handle(window: &Window) -> Result<HWND> {
    let handle = HasWindowHandle::window_handle(window).map_err(|_| Error::from(E_POINTER))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(HWND(handle.hwnd.get() as _)),
        _ => Err(E_POINTER.into()),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Browsing {
    Shared,
    Private,
    Quick,
}

impl Browsing {
    fn partition(self, profile: &ProfileId) -> Partition {
        match self {
            Self::Private => Partition::Private,
            Self::Quick => Partition::Quick,
            Self::Shared => Partition::Profile(profile.clone()),
        }
    }
}

impl Partition {
    fn profile_name(&self) -> Option<&str> {
        match self {
            Self::Private => None,
            Self::Quick => Some("MagpieQuickWindow"),
            Self::Profile(profile) => profile.webview_name(),
        }
    }
}

pub const AUTOPLAY_POLICY_ARGUMENT: &str = "--autoplay-policy=document-user-activation-required";

pub fn additional_browser_arguments() -> &'static str {
    AUTOPLAY_POLICY_ARGUMENT
}

pub fn environment_options(language: Language) -> ICoreWebView2EnvironmentOptions {
    let options = CoreWebView2EnvironmentOptions::default();
    unsafe {
        options.set_additional_browser_arguments(additional_browser_arguments().to_owned());
    }
    if let Some(locale) = language.chosen() {
        unsafe { options.set_language(locale.tag().to_owned()) };
    }
    unsafe { options.set_scheme_registrations(vec![Some(scheme::registration())]) };
    options.into()
}

fn launch(folder: &Path, language: Language) -> Launch {
    let (sender, receiver) = oneshot::channel();
    let completed = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |result, environment| {
            let environment = result.and_then(|()| environment.ok_or_else(|| E_POINTER.into()));
            sender.send(environment).ok();
            Ok(())
        },
    ));
    let options = environment_options(language);
    let started = unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &HSTRING::from(folder.as_os_str()),
            &options,
            &completed,
        )
    };
    let created = async move {
        started?;
        let environment: ICoreWebView2Environment =
            receiver.await.map_err(|_| Error::from(E_ABORT))??;
        environment.cast::<ICoreWebView2Environment10>()
    };
    created.boxed_local().shared()
}

impl Generation {
    fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

impl Environment {
    pub fn new(folder: &Path, language: Language) -> Self {
        let running = Running {
            generation: Generation::default(),
            launch: launch(folder, language),
        };
        Self(Rc::new(Browser {
            folder: folder.to_owned(),
            language,
            running: RefCell::new(running),
        }))
    }

    fn running(&self) -> Running {
        self.0.running.borrow().clone()
    }

    async fn launched(&self) -> Result<(ICoreWebView2Environment10, Generation)> {
        let Running { generation, launch } = self.running();
        let environment = launch.await.inspect_err(|_| self.restart(generation))?;
        Ok((environment, generation))
    }

    fn restart(&self, dead: Generation) {
        let mut running = self.0.running.borrow_mut();
        if running.generation != dead {
            return;
        }
        *running = Running {
            generation: dead.next(),
            launch: launch(&self.0.folder, self.0.language),
        };
    }
}

fn failed(anchor: &SharedProfile) -> bool {
    anchor.peek().is_some_and(Result::is_err)
}

impl Profiles {
    fn of(&mut self, generation: Generation) -> &mut HashMap<Partition, SharedProfile> {
        if self.generation != generation {
            *self = Self {
                generation,
                anchors: HashMap::new(),
            };
        }
        self.anchors.retain(|_, anchor| !failed(anchor));
        &mut self.anchors
    }
}

fn controller_options(
    environment: &ICoreWebView2Environment10,
    partition: &Partition,
) -> Result<ICoreWebView2ControllerOptions> {
    let options = unsafe { environment.CreateCoreWebView2ControllerOptions() }?;
    unsafe { options.SetIsInPrivateModeEnabled(!matches!(partition, Partition::Profile(_))) }?;
    if let Some(name) = partition.profile_name() {
        unsafe { options.SetProfileName(&HSTRING::from(name)) }?;
    }
    Ok(options)
}

fn container(parent: HWND) -> Result<Container> {
    register_container_class();
    let window = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            CONTAINER_CLASS,
            PCWSTR::null(),
            WS_CHILD | WS_CLIPCHILDREN,
            0,
            0,
            0,
            0,
            Some(parent),
            None,
            Some(instance()?),
            None,
        )
    }?;
    Ok(Container(window))
}

async fn controller(
    environment: &ICoreWebView2Environment10,
    container: &Container,
    partition: &Partition,
) -> Result<ICoreWebView2Controller> {
    let options = controller_options(environment, partition)?;
    let (sender, receiver) = oneshot::channel();
    let completed = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |result, controller| {
            let controller = result.and_then(|()| controller.ok_or_else(|| E_POINTER.into()));
            sender.send(controller).ok();
            Ok(())
        },
    ));
    unsafe {
        environment.CreateCoreWebView2ControllerWithOptions(container.0, &options, &completed)
    }?;
    receiver.await.map_err(|_| Error::from(E_ABORT))?
}

async fn native(parent: HWND, browser: Environment, partition: Partition) -> Result<Created> {
    let (environment, generation) = browser.launched().await?;
    let container = container(parent)?;
    let controller = controller(&environment, &container, &partition).await?;
    let webview = unsafe { controller.CoreWebView2() }?;
    let native = Native {
        controller,
        webview,
        container,
        requested: Requested::default(),
        registrations: Registrations::default(),
    };
    Ok(Created {
        native,
        environment: environment.into(),
        generation,
    })
}

impl Runtime {
    pub fn new(window: &Window, setup: Setup, settings: &Settings) -> Result<Rc<Self>> {
        let runtime = Self {
            parent: window_handle(window)?,
            window: window.window_handle(),
            profiles: RefCell::default(),
            environment: setup.environment,
            browsing: setup.browsing,
            settings: Rc::new(RefCell::new(settings.clone())),
            dark_overrides: RefCell::default(),
            shield: setup.shield,
            sponsorblock: Arc::default(),
            shortcuts: RefCell::new(setup.shortcuts),
            escape: Cell::default(),
            zooms: setup.zooms,
            permissions: setup.permissions,
            backdrops: setup.backdrops,
        };
        settings.privacy.apply_shield(&runtime.shield);
        Ok(Rc::new(runtime))
    }

    pub fn shield(&self) -> &Arc<Shield> {
        &self.shield
    }

    pub(super) fn search(&self) -> crate::config::Search {
        self.settings.borrow().general.search.clone()
    }

    pub fn shortcuts(&self, bindings: Vec<KeyBinding>) {
        self.shortcuts.replace(bindings);
    }

    pub fn configure(&self, settings: &Settings) {
        *self.settings.borrow_mut() = settings.clone();
        settings.privacy.apply_shield(&self.shield);
        let profiles = self.profiles.borrow();
        let ready = profiles
            .anchors
            .values()
            .filter_map(|profile| profile.peek());
        for profile in ready.flatten() {
            report(profile.apply(settings));
        }
    }

    fn anchor(&self, partition: Partition) -> SharedProfile {
        let page = native(self.parent, self.environment.clone(), partition);
        let settings = Rc::clone(&self.settings);
        async move {
            let profile = Profile::anchored(page.await?.native)?;
            report(profile.apply(&settings.borrow()));
            Ok(Rc::new(profile))
        }
        .boxed_local()
        .shared()
    }

    fn take_profile(&self, partition: &Partition) -> Option<SharedProfile> {
        let generation = self.environment.running().generation;
        self.profiles.borrow_mut().of(generation).remove(partition)
    }

    fn profile(&self, partition: &Partition) -> SharedProfile {
        let generation = self.environment.running().generation;
        self.profiles
            .borrow_mut()
            .of(generation)
            .entry(partition.clone())
            .or_insert_with(|| self.anchor(partition.clone()))
            .clone()
    }

    fn uses(&self, partition: &Partition) -> bool {
        matches!(
            (self.browsing, partition),
            (Browsing::Private, Partition::Private)
                | (Browsing::Quick, Partition::Quick)
                | (Browsing::Shared, Partition::Profile(_))
        )
    }

    fn clearable(&self, partition: Partition) -> SharedProfile {
        match self.uses(&partition) {
            true => self.profile(&partition),
            false => self.anchor(partition),
        }
    }

    pub fn forget_profile(&self, profile: &ProfileId) {
        self.take_profile(&Partition::Profile(profile.clone()));
    }

    pub fn delete_profile(&self, profile: &ProfileId) -> impl Future<Output = Result<()>> + use<> {
        let partition = Partition::Profile(profile.clone());
        let anchor = self
            .take_profile(&partition)
            .unwrap_or_else(|| self.anchor(partition));
        async move { anchor.await?.delete() }
    }

    pub(super) fn restart(&self, dead: Generation) {
        self.environment.restart(dead);
    }

    pub(crate) fn privacy(&self) -> Privacy {
        self.settings.borrow().privacy
    }

    pub(super) fn language(&self) -> Language {
        self.settings.borrow().general.language
    }

    pub(super) fn classic_scrollbars(&self) -> Switch {
        self.settings.borrow().classic_scrollbars
    }

    pub(super) fn background_play(&self) -> Switch {
        self.settings.borrow().background_play
    }

    pub fn dark_mode(&self) -> darkmode::Config {
        let settings = self.settings.borrow();
        settings.dark_mode.overridden(&self.dark_overrides.borrow())
    }

    pub fn override_dark_mode(&self, page: &Url) {
        let settings = self.settings.borrow();
        self.dark_overrides
            .borrow_mut()
            .toggle(&settings.dark_mode, page);
    }

    pub(super) fn backdrop(&self, page: &Url, surfaces: Surfaces) -> Backdrop {
        let dark_mode = self.dark_mode().mode(page);
        self.backdrops.borrow().choose(page, dark_mode, surfaces)
    }

    pub(super) fn remember_backdrop(&self, page: &Url, measured: Backdrop) {
        self.backdrops.borrow_mut().remember(page, measured);
    }

    pub(super) fn focus(&self) -> Ref<'_, Focus> {
        Ref::map(self.settings.borrow(), |settings| &settings.focus)
    }

    pub(super) fn reader(&self) -> reader::Config {
        self.settings.borrow().reader
    }

    pub(super) fn sponsorblock_answer(
        &self,
        request: Request,
    ) -> impl FnOnce() -> Reply + Send + 'static {
        let client = Arc::clone(&self.sponsorblock);
        let config = self.settings.borrow().sponsorblock.clone();
        move || sponsorblock::answer(&client, &config, &request)
    }

    pub(super) fn asks_where_to_save(&self) -> bool {
        self.settings.borrow().general.downloads.ask.on()
    }

    pub(super) fn default_zoom(&self) -> Zoom {
        self.settings.borrow().default_zoom
    }

    pub(super) fn zoom(&self, url: &Url) -> Zoom {
        let default = self.default_zoom();
        site(url).map_or(default, |site| self.zooms.borrow().of(&site, default))
    }

    pub(super) fn set_zoom(&self, url: &Url, zoom: Zoom) {
        if let Some(site) = site(url) {
            self.set_site_zoom(&site, zoom);
        }
    }

    fn set_site_zoom(&self, site: &str, zoom: Zoom) {
        self.zooms.borrow_mut().set(site, zoom, self.default_zoom());
    }

    pub fn reset_zoom(&self, site: &str) {
        self.set_site_zoom(site, self.default_zoom());
    }

    pub fn site_zooms(&self) -> BTreeMap<String, Zoom> {
        self.zooms.borrow().sites().clone()
    }

    pub fn permissions(&self) -> Ref<'_, Permissions> {
        self.permissions.borrow()
    }

    pub(super) fn permission(&self, origin: &Origin, kind: Kind) -> State {
        self.permissions.borrow().state(origin, kind)
    }

    pub fn set_permission(&self, origin: &Origin, kind: Kind, state: State) {
        let saved = self.permissions.borrow_mut().set(origin, kind, state);
        if let Err(error) = saved {
            eprintln!("magpie: could not save the site permissions: {error}");
        }
    }

    pub fn clear_browsing_data(
        &self,
        profiles: &[ProfileId],
    ) -> impl Future<Output = Result<()>> + use<> {
        let partitions = match self.browsing {
            Browsing::Private => vec![Partition::Private],
            Browsing::Quick => vec![Partition::Quick],
            Browsing::Shared => profiles.iter().cloned().map(Partition::Profile).collect(),
        };
        let anchors: Vec<SharedProfile> = partitions
            .into_iter()
            .map(|partition| self.clearable(partition))
            .collect();
        async move {
            let clearing = anchors
                .into_iter()
                .map(|anchor| async move { anchor.await?.clear().await });
            future::try_join_all(clearing).await.map(drop)
        }
    }

    pub fn memory(&self, frames: Vec<FrameId>) -> impl Future<Output = Result<Memory>> + 'static {
        let launch = self.environment.running().launch;
        async move {
            let environment = launch.await?.cast::<ICoreWebView2Environment13>()?;
            memory::measure(&environment, frames).await
        }
    }

    fn adopt_profile(&self, partition: Partition, created: &Created) -> Result<()> {
        let mut profiles = self.profiles.borrow_mut();
        let anchors = profiles.of(created.generation);
        if anchors.contains_key(&partition) {
            return Ok(());
        }
        let profile = Profile::of(&created.native.webview)?;
        profile.apply(&self.settings.borrow())?;
        let ready = future::ready(Ok(Rc::new(profile))).boxed_local().shared();
        anchors.insert(partition, ready);
        Ok(())
    }

    pub(super) async fn native(&self, profile: &ProfileId) -> Result<Created> {
        let partition = self.browsing.partition(profile);
        let created = native(self.parent, self.environment.clone(), partition.clone()).await?;
        report(self.adopt_profile(partition, &created));
        Ok(created)
    }

    pub(super) fn focus_shell(&self) {
        unsafe { SetFocus(Some(self.parent)) }.ok();
    }

    pub fn route_escape(&self, escape: Escape) {
        self.escape.set(escape);
    }

    fn claims_escape(&self, keystroke: &Keystroke) -> bool {
        self.escape.get() == Escape::Shell
            && keystroke.key == ESCAPE
            && !keystroke.modifiers.modified()
    }

    pub(super) fn handles(&self, keystroke: &Keystroke) -> bool {
        self.claims_escape(keystroke)
            || self.shortcuts.borrow().iter().any(|binding| {
                binding.match_keystrokes(std::slice::from_ref(keystroke)) == Some(false)
            })
    }

    pub fn window(&self) -> AnyWindowHandle {
        self.window
    }

    pub(super) fn press(&self, keystroke: Keystroke, cx: &mut App) {
        let window = self.window;
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| window.dispatch_keystroke(keystroke, cx))
                .ok();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::profile::Profiles;

    #[test]
    fn private_peek_and_quick_window_never_use_a_space_partition() {
        let id = Profiles::default().create("Work").unwrap();
        assert!(Browsing::Shared.partition(&id) == Partition::Profile(id.clone()));
        assert!(Browsing::Private.partition(&id) == Partition::Private);
        assert!(Browsing::Quick.partition(&id) == Partition::Quick);
        assert_ne!(
            Partition::Private.profile_name(),
            Partition::Quick.profile_name()
        );
    }
}
