use crate::{direction::Direction, theme::Mode};
use gfx_ui::{
    elements::{DynChildId, DynMutationBatch},
    input::{KeyCode, ModifiersState},
};
use std::{fmt, rc::Rc, time::Duration};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SonnerId {
    Number(i64),
    Text(String),
}
impl From<&str> for SonnerId {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}
impl From<String> for SonnerId {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}
impl fmt::Display for SonnerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(id) => id.fmt(f),
            Self::Text(id) => id.fmt(f),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SonnerKind {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SonnerDuration {
    After(Duration),
    Persistent,
}
impl SonnerDuration {
    pub(super) fn resolve(self, fallback: Duration) -> Option<Duration> {
        match self {
            Self::Persistent => None,
            Self::After(duration) if duration.is_zero() => Some(fallback),
            Self::After(duration) => Some(duration),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Position {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}
impl Position {
    pub(super) const COUNT: usize = 6;

    pub(super) fn top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopCenter | Self::TopRight)
    }

    pub(super) fn x(self, window_width: f32, width: f32, offset: Offset) -> f32 {
        match self {
            Self::TopLeft | Self::BottomLeft => offset.left,
            Self::TopCenter | Self::BottomCenter => (window_width - width) * 0.5,
            Self::TopRight | Self::BottomRight => window_width - width - offset.right,
        }
    }

    pub(super) fn right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }

    pub(super) fn directions(self) -> [Option<SwipeDirection>; 2] {
        use SwipeDirection::*;
        [
            Some(if self.top() { Up } else { Down }),
            match self {
                Self::TopLeft | Self::BottomLeft => Some(Left),
                Self::TopRight | Self::BottomRight => Some(Right),
                Self::TopCenter | Self::BottomCenter => None,
            },
        ]
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offset {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
impl Offset {
    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeDirection {
    Up,
    Down,
    Left,
    Right,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseReason {
    Dismissed,
    Action,
    Cancel,
    Timeout,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionOutcome {
    Dismiss,
    KeepOpen,
}
#[derive(Clone)]
pub struct SonnerAction {
    pub label: String,
    pub(super) run: Rc<dyn Fn() -> anyhow::Result<ActionOutcome>>,
}
impl SonnerAction {
    pub fn new(
        label: impl Into<String>,
        handler: impl Fn() -> anyhow::Result<ActionOutcome> + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            run: Rc::new(handler),
        }
    }
}
pub type SonnerCallback = Rc<dyn Fn(&SonnerEntry)>;

/// Omitted options retain their values on same-ID updates. An empty description clears it.
#[derive(Clone, Default)]
pub struct SonnerOptions {
    pub id: Option<SonnerId>,
    pub toaster_id: Option<String>,
    pub description: Option<String>,
    pub duration: Option<SonnerDuration>,
    pub position: Option<Position>,
    pub rich_colors: Option<bool>,
    pub invert: Option<bool>,
    pub dismissible: Option<bool>,
    pub close_button: Option<bool>,
    pub unstyled: Option<bool>,
    pub action: Option<SonnerAction>,
    pub cancel: Option<SonnerAction>,
    pub on_dismiss: Option<SonnerCallback>,
    pub on_auto_close: Option<SonnerCallback>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SonnerEntry {
    pub id: SonnerId,
    pub toaster_id: Option<String>,
    pub title: String,
    pub description: String,
    pub kind: SonnerKind,
    pub position: Option<Position>,
    pub action: Option<String>,
    pub cancel: Option<String>,
    pub closed: Option<CloseReason>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SonnerHotkey {
    pub key: KeyCode,
    pub modifiers: ModifiersState,
    pub label: String,
}
impl Default for SonnerHotkey {
    fn default() -> Self {
        Self {
            key: KeyCode::KeyT,
            modifiers: ModifiersState::ALT,
            label: "altKey+T".into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ToasterProps {
    pub id: Option<String>,
    pub position: Position,
    pub hotkey: Option<SonnerHotkey>,
    pub mode: Option<Mode>,
    pub duration: Duration,
    pub visible_toasts: usize,
    pub gap: f32,
    pub close_button: bool,
    pub expand: bool,
    pub rich_colors: bool,
    pub invert: bool,
    pub unstyled: bool,
    pub offset: Offset,
    pub mobile_offset: Offset,
    pub direction: Direction,
    pub swipe_directions: Option<Vec<SwipeDirection>>,
    pub container_label: String,
    pub close_label: String,
}
impl Default for ToasterProps {
    fn default() -> Self {
        Self {
            id: None,
            position: Position::BottomRight,
            hotkey: Some(SonnerHotkey::default()),
            mode: None,
            duration: Duration::from_secs(4),
            visible_toasts: 3,
            gap: 14.0,
            close_button: false,
            expand: false,
            rich_colors: false,
            invert: false,
            unstyled: false,
            offset: Offset::all(24.0),
            mobile_offset: Offset::all(16.0),
            direction: Direction::Ltr,
            swipe_directions: None,
            container_label: "Notifications".into(),
            close_label: "Close toast".into(),
        }
    }
}

type PromiseRenderer<T> = Rc<dyn Fn(&T) -> (String, SonnerOptions)>;
pub struct SonnerPromise<T, E> {
    pub loading: Option<String>,
    pub options: SonnerOptions,
    pub success: PromiseRenderer<T>,
    pub error: PromiseRenderer<E>,
    pub finally: Option<Rc<dyn Fn()>>,
}

#[derive(Clone)]
pub(super) struct CustomContent(pub Rc<CustomFactory>);
type CustomFactory = dyn Fn(&mut DynMutationBatch) -> anyhow::Result<DynChildId>;

pub(super) struct Notice {
    pub serial: u64,
    pub id: SonnerId,
    pub kind: SonnerKind,
    pub title: String,
    pub options: SonnerOptions,
    pub custom: Option<CustomContent>,
}
impl Notice {
    pub fn snapshot(&self, closed: Option<CloseReason>) -> SonnerEntry {
        let options = &self.options;
        SonnerEntry {
            id: self.id.clone(),
            toaster_id: options.toaster_id.clone(),
            title: self.title.clone(),
            description: options.description.clone().unwrap_or_default(),
            kind: self.kind,
            position: options.position,
            action: options.action.as_ref().map(|action| action.label.clone()),
            cancel: options.cancel.as_ref().map(|action| action.label.clone()),
            closed,
        }
    }
}

pub(super) fn merge_options(mut options: SonnerOptions, patch: SonnerOptions) -> SonnerOptions {
    macro_rules! retain {
        ($($field:ident),+ $(,)?) => {
            $(if patch.$field.is_some() { options.$field = patch.$field; })+
        };
    }
    retain!(
        id,
        toaster_id,
        description,
        duration,
        position,
        rich_colors,
        invert,
        dismissible,
        close_button,
        unstyled,
        action,
        cancel,
        on_dismiss,
        on_auto_close,
    );
    options
}
