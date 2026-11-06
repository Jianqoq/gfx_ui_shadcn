use super::{
    Toast, ToastAction, ToastClose, ToastContent, ToastDescription, ToastHandle, ToastKind,
    ToastPhase, ToastPortal, ToastProvider, ToastProviderProps, ToastSwipe, ToastTitle,
    ToastViewport, toast,
};
use crate::{
    bindings::Bindings,
    spinner::{Spinner, SpinnerProps},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    motion::MotionPolicy,
    prelude::*,
    var::StateCell,
};

#[component(hierarchy:root {content portal})]
pub struct Toaster<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: ToastProvider,
    #[child]
    pub content: W,
    #[child]
    pub portal: ToastPortal<ToastViewport>,
}
impl<W: Widget + StyleExt + 'static> Toaster<W> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ToastProviderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let global = toast();
        self.root.configure(
            ctx,
            ToastProviderProps {
                manager: props.manager.or(Some(&global)),
                timeout: props.timeout,
                limit: props.limit,
            },
        )?;
        self.portal.content.configure(ctx, &self.root.context())?;
        self.portal.content.default_rows(theme.clone());
        Ok(())
    }
    pub fn context(&self) -> super::ToastContext {
        self.root.context()
    }
}

#[component(hierarchy:root {icons {success info warning error loading} text {title description} action close},initialize:initialize)]
pub(super) struct DefaultBody {
    #[child]
    root: Rect,
    #[child]
    icons: Rect,
    #[child]
    success: Svg,
    #[child]
    info: Svg,
    #[child]
    warning: Svg,
    #[child]
    error: Svg,
    #[child]
    loading: Spinner,
    #[child]
    text: Rect,
    #[child]
    title: ToastTitle,
    #[child]
    description: ToastDescription,
    #[child]
    action: ToastAction,
    #[child]
    close: ToastClose,
    #[default(Bindings::default())]
    bindings: Bindings,
}
const SUCCESS: &str = r#"<circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/>"#;
const INFO: &str = r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4m0-4h.01"/>"#;
const WARNING: &str = r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.46 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4m0 4h.01"/>"#;
const ERROR: &str = r#"<path d="M8 2h8l6 6v8l-6 6H8l-6-6V8zM9 9l6 6m0-6-6 6"/>"#;

impl DefaultBody {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub(super) fn build_row(
        row: &mut Toast<ToastContent<Self>>,
        ctx: &mut BuildContext,
        theme: &Theme,
        toast: &ToastHandle,
    ) -> gfx_ui::errors::Result<()> {
        row.configure(ctx, theme, toast, &[ToastSwipe::Down, ToastSwipe::Right])?;
        row.automation_id(format!("toast-{}", toast.snapshot()?.id));
        row.content.configure();
        let body = &mut row.content.content;
        body.text
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_column())
            .gap(px(4.0));
        body.title.configure(ctx, theme, toast)?;
        body.description.configure(ctx, theme, toast)?;
        body.action.configure(ctx, theme, toast)?;
        body.action.automation_id("toast-action");
        body.close.configure(ctx, theme, toast)?;
        body.close.automation_id("toast-close");
        body.configure_icons(ctx, theme, toast)
    }
    fn configure_icons(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        toast: &ToastHandle,
    ) -> gfx_ui::errors::Result<()> {
        let (_, record) = toast.record()?;
        let entry = record.entry.clone();
        let update = entry.clone();
        let kind = StateCell::new(entry.get_ref().kind);
        let value = kind.clone();
        let watch = entry.watch(move || value.set_if_changed(update.get_ref().kind));
        self.bindings.on_retire(move || drop(watch));
        let tokens = theme.tokens.clone();
        let fg = self.bindings.cell([tokens.dependency()], move || {
            tokens.get_val().popover_foreground
        });
        let tokens = theme.tokens.clone();
        let danger = self
            .bindings
            .cell([tokens.dependency()], move || tokens.get_val().destructive);
        for (icon, kind_value, path, color) in [
            (&mut self.success, ToastKind::Success, SUCCESS, &fg),
            (&mut self.info, ToastKind::Info, INFO, &fg),
            (&mut self.warning, ToastKind::Warning, WARNING, &fg),
            (&mut self.error, ToastKind::Error, ERROR, &danger),
        ] {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{path}</svg>"#
            );
            icon.data(&svg)?;
            icon.width(px(16.0)).height(px(16.0)).current_color(color);
            bind_visibility(icon.as_mut(), &self.bindings, &kind, move |kind| {
                kind == kind_value
            });
        }
        self.icons.width(px(16.0)).height(px(16.0)).flex_shrink(0.0);
        self.icons.semantics_handle().set_excluded(true);
        bind_visibility(self.icons.as_mut(), &self.bindings, &kind, |kind| {
            kind != ToastKind::Default
        });
        let policy = theme.motion.clone();
        let stack = record.stack.clone();
        let loading = kind.clone();
        // A retained hidden icon may be created before its visibility event runs. Gate its
        // repeating timeline on the same state that makes the loading content visible.
        let loading_policy = self.bindings.cell(
            [policy.dependency(), stack.dependency(), kind.dependency()],
            move || {
                let stack = stack.get_val();
                if loading.get_val() == ToastKind::Loading
                    && stack.phase != ToastPhase::Ending
                    && !stack.limited
                    && (stack.index == 0 || stack.expanded)
                {
                    policy.get_val()
                } else {
                    MotionPolicy::Instant
                }
            },
        );
        let loading_theme = Theme {
            motion: loading_policy.as_state().clone(),
            ..theme.clone()
        };
        self.loading
            .configure(ctx, &loading_theme, SpinnerProps::default())?;
        bind_visibility(self.loading.root.as_mut(), &self.bindings, &kind, |kind| {
            kind == ToastKind::Loading
        });
        Ok(())
    }
}
fn bind_visibility<W: Widget + StyleExt>(
    widget: &mut W,
    bindings: &Bindings,
    source: &StateCell<ToastKind>,
    show: impl Fn(ToastKind) -> bool + 'static,
) {
    let kind = source.clone();
    let visible = bindings.cell([kind.dependency()], move || show(kind.get_val()));
    let flag = visible.clone();
    let display = bindings.cell([flag.dependency()], move || {
        if flag.get_val() {
            Display::Flex
        } else {
            Display::None
        }
    });
    widget.visible(&visible).display(&display);
}
