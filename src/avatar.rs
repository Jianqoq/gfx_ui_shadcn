//! Native translation of the pinned Base Avatar parts and image/fallback lifetimes.
mod children;
mod context;
mod fallback;
mod group_spacing;
mod image;
mod media;
mod outline;
mod parts;
mod skin;
mod structure;
pub use children::AvatarChildrenHandle;
pub use fallback::{AvatarFallback, AvatarFallbackRender};
use gfx_ui::{
    utils::brush::ImageBrush,
    var::{State, StateCell},
};
pub use image::{AvatarImage, AvatarImageRender, AvatarImageSurface};
pub use parts::{
    Avatar, AvatarBadge, AvatarContainer, AvatarGroup, AvatarGroupCount, AvatarIcon, AvatarRender,
};
use std::{rc::Rc, time::Duration};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    #[default]
    Default,
    Sm,
    Lg,
}
impl AvatarSize {
    pub fn pixels(self) -> f32 {
        match self {
            Self::Sm => 24.0,
            Self::Default => 32.0,
            Self::Lg => 40.0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageLoadingStatus {
    #[default]
    Idle,
    Loading,
    Loaded,
    Error,
}
/// Loading belongs to the application's resource/message boundary. Ready shares the actual
/// image brush cache with native paint; no component-specific HTTP client or decoded cache.
#[derive(Clone, Debug, PartialEq)]
pub enum AvatarImageSource {
    Missing,
    Loading,
    Ready(ImageBrush),
    Error,
}
#[derive(Clone)]
pub struct AvatarImageState {
    pub source: State<AvatarImageSource>,
}
impl Default for AvatarImageState {
    fn default() -> Self {
        Self {
            source: State::new(AvatarImageSource::Missing),
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct AvatarProps<'a> {
    pub size: AvatarSize,
    pub size_source: Option<&'a StateCell<AvatarSize>>,
}
#[derive(Clone, Copy, Default)]
pub struct AvatarImageProps<'a> {
    pub alt: Option<&'a str>,
    pub automation_id: Option<&'a str>,
}
#[derive(Clone, Copy, Default)]
pub struct AvatarFallbackProps<'a> {
    pub delay: Option<Duration>,
    pub delay_source: Option<&'a StateCell<Option<Duration>>>,
    pub automation_id: Option<&'a str>,
}
pub type LoadingStatusHandler = Rc<dyn Fn(ImageLoadingStatus) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct AvatarImageEvents {
    pub on_loading_status_change: Option<LoadingStatusHandler>,
}
impl AvatarImageEvents {
    pub fn new(f: impl Fn(ImageLoadingStatus) -> anyhow::Result<()> + 'static) -> Self {
        Self {
            on_loading_status_change: Some(Rc::new(f)),
        }
    }
}
pub use context::AvatarContext;
