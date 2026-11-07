use std::{fmt, rc::Rc, time::Duration};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(String);
impl ToastId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl fmt::Display for ToastId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastKind {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPriority {
    #[default]
    Low,
    High,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastTimeout {
    #[default]
    Default,
    Persistent,
    After(Duration),
}
impl ToastTimeout {
    pub(super) fn resolve(self, default: Duration) -> Duration {
        match self {
            Self::Default => default,
            Self::Persistent => Duration::ZERO,
            Self::After(duration) => duration,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPhase {
    #[default]
    Starting,
    Open,
    Ending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastSwipe {
    Left,
    Right,
    Up,
    Down,
}

pub type ToastCallback = Rc<dyn Fn()>;
pub type ToastActionHandler = Rc<dyn Fn() -> anyhow::Result<()>>;

#[derive(Clone)]
pub struct ToastActionSpec {
    pub label: String,
    pub disabled: bool,
    pub on_activate: ToastActionHandler,
}
impl ToastActionSpec {
    pub fn new(
        label: impl Into<String>,
        action: impl Fn() -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            on_activate: Rc::new(action),
        }
    }
}

/// A patch preserves omitted fields. Set an empty title/description or explicitly clear an
/// action/callback with Some(None).
#[derive(Clone, Default)]
pub struct ToastUpdate {
    pub title: Option<String>,
    pub description: Option<String>,
    pub kind: Option<ToastKind>,
    pub priority: Option<ToastPriority>,
    pub timeout: Option<ToastTimeout>,
    pub action: Option<Option<ToastActionSpec>>,
    pub on_close: Option<Option<ToastCallback>>,
    pub on_remove: Option<Option<ToastCallback>>,
}
impl ToastUpdate {
    pub fn title(title: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::default()
        }
    }
}

#[derive(Clone, Default)]
pub struct ToastOptions {
    pub id: Option<ToastId>,
    pub content: ToastUpdate,
}
impl ToastOptions {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: None,
            content: ToastUpdate::title(title),
        }
    }
}

pub struct ToastPromise<T, E> {
    pub loading: ToastOptions,
    pub success: Rc<dyn Fn(&T) -> ToastUpdate>,
    pub error: Rc<dyn Fn(&E) -> ToastUpdate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastEntry {
    pub id: ToastId,
    pub title: String,
    pub description: String,
    pub action_label: Option<String>,
    pub action_disabled: bool,
    pub kind: ToastKind,
    pub priority: ToastPriority,
    pub phase: ToastPhase,
    pub limited: bool,
    pub update_key: u64,
}

#[derive(Clone, Default)]
pub(super) struct Data {
    pub title: String,
    pub description: String,
    pub kind: ToastKind,
    pub priority: ToastPriority,
    pub timeout: ToastTimeout,
    pub action: Option<ToastActionSpec>,
    pub on_close: Option<ToastCallback>,
    pub on_remove: Option<ToastCallback>,
}
impl Data {
    pub fn apply(&mut self, patch: ToastUpdate) {
        if let Some(value) = patch.title {
            self.title = value;
        }
        if let Some(value) = patch.description {
            self.description = value;
        }
        if let Some(value) = patch.kind {
            self.kind = value;
        }
        if let Some(value) = patch.priority {
            self.priority = value;
        }
        if let Some(value) = patch.timeout {
            self.timeout = value;
        }
        if let Some(value) = patch.action {
            self.action = value;
        }
        if let Some(value) = patch.on_close {
            self.on_close = value;
        }
        if let Some(value) = patch.on_remove {
            self.on_remove = value;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Stack {
    pub index: usize,
    pub offset: f32,
    pub front_height: f32,
    pub expanded: bool,
    pub limited: bool,
    pub phase: ToastPhase,
    pub swipe: Option<ToastSwipe>,
}
