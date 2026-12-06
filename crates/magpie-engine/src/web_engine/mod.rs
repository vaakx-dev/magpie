mod capture;
mod error;
mod hibernation;
mod intercept;
mod lifecycle;
mod navigation;
mod policy;
mod script;

use std::sync::Arc;

use url::Url;

pub use capture::{CaptureOptions, CapturedImage, ImageFormat};
pub use error::{Error, Result};
pub use hibernation::{
    DEFAULT_HIBERNATE_AFTER_SECS, DEFAULT_MAX_ACTIVE_RENDERERS, DEFAULT_SOFT_SLEEP_AFTER_SECS,
    FormField, FormState, HibernationPolicy, HibernationSnapshot, ScrollOffset, Thumbnail,
};
pub use intercept::{InterceptDecision, RequestInfo, RequestInterceptor};
pub use lifecycle::{SpaceId, StorageMode, TabId, TabOptions, TabState, Visibility};
pub use navigation::{NavigationState, ReloadMode};
pub use policy::{OriginRelation, SpacePolicy};
pub use script::{InjectionTiming, ScriptId, ScriptInjection};

pub trait WebTab {
    fn id(&self) -> TabId;
    fn space(&self) -> &SpaceId;
    fn state(&self) -> TabState;
    fn navigation(&self) -> NavigationState;
    fn navigate(&mut self, url: &Url) -> Result<()>;
    fn reload(&mut self, mode: ReloadMode) -> Result<()>;
    fn stop(&mut self) -> Result<()>;
    fn go_back(&mut self) -> Result<()>;
    fn go_forward(&mut self) -> Result<()>;
    fn set_visibility(&mut self, visibility: Visibility) -> Result<()>;
    fn set_policy(&mut self, policy: SpacePolicy) -> Result<()>;
    fn policy(&self) -> SpacePolicy;
    fn add_script(&mut self, script: ScriptInjection) -> Result<ScriptId>;
    fn remove_script(&mut self, id: &ScriptId) -> Result<()>;
    fn evaluate(&mut self, source: &str) -> Result<String>;
    fn capture(&mut self, options: CaptureOptions) -> Result<CapturedImage>;
    fn hibernate(&mut self) -> Result<HibernationSnapshot>;
    fn restore(&mut self, snapshot: &HibernationSnapshot) -> Result<()>;
    fn close(&mut self) -> Result<()>;
}

pub trait WebEngine {
    type Tab: WebTab;

    fn name(&self) -> &'static str;
    fn open_tab(&mut self, options: TabOptions) -> Result<Self::Tab>;
    fn restore_tab(
        &mut self,
        space: SpaceId,
        storage: StorageMode,
        snapshot: &HibernationSnapshot,
    ) -> Result<Self::Tab>;
    fn set_interceptor(&mut self, interceptor: Option<Arc<dyn RequestInterceptor>>) -> Result<()>;
}
