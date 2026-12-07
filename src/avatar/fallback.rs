//! Conditional source fallback content has a fresh native lifetime after every hidden interval.
use super::{
    AvatarContext, AvatarFallbackProps, ImageLoadingStatus,
    media::Delay,
    skin,
    structure::{Kind, Part},
};
use crate::{
    bindings::Bindings,
    native_alias::native_alias,
    owner::Owner,
    theme::{Mode, Theme, Tokens},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    var::{State, StateCell},
};
use std::{cell::RefCell, rc::Rc};
type Content =
    Rc<dyn for<'a> Fn(&mut DynChildren, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>>;
#[derive(WidgetTrace)]
pub struct AvatarFallback {
    #[widget_trace]
    pub inner: Box<DynSlot>,
    owner: Owner,
    bindings: Bindings,
    delay: Rc<Delay>,
    delay_source: Option<gfx_ui::var::StateCell<Option<std::time::Duration>>>,
    context: Option<AvatarContext>,
    tokens: StateCell<Tokens>,
    content: Rc<RefCell<Option<Content>>>,
    automation_id: State<Option<String>>,
    shown: bool,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<AvatarFallback>> {
    let mut inner = DynSlot::build(ctx)?;
    inner.width(pct(100.0)).height(pct(100.0));
    let owner = Owner::new(ctx, inner.as_ref(), "AvatarFallback")?;
    let delay = Rc::new(Delay::new(ctx, inner.as_ref())?);
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(AvatarFallback {
        inner,
        owner,
        bindings,
        delay,
        delay_source: None,
        context: None,
        tokens: StateCell::new(Tokens::neutral(Mode::Light)),
        content: Rc::new(RefCell::new(None)),
        automation_id: State::new(None),
        shown: false,
    }))
}
fn before(
    v: &mut AvatarFallback,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.owner.validate(ctx)?;
    if let Some(source) = &v.delay_source {
        v.delay.configure(source.get_val())?;
    }
    let show = v.context.as_ref().is_some_and(|c| {
        c.loading_status()
            .is_ok_and(|s| s != ImageLoadingStatus::Loaded)
    }) && v.delay.ready()
        && v.content.borrow().is_some();
    if v.shown != show {
        v.shown = show;
        if show {
            let content = v.content.borrow().as_ref().unwrap().clone();
            let tokens = v.tokens.clone();
            let automation_id = v.automation_id.clone();
            v.inner
                .handle()
                .set_with::<FallbackSurface, _>(move |surface, ctx| {
                    surface.configure(ctx, &tokens, automation_id)?;
                    content(&mut surface.root, ctx)
                })
                .map_err(anyhow::Error::from)?;
        } else {
            v.inner.handle().clear().map_err(anyhow::Error::from)?;
        }
    }
    v.inner.visible(show);
    v.inner.before_compute_layout(ctx, visible)
}
fn hit(
    v: &AvatarFallback,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([] AvatarFallback=>DynSlot,build:build,before:before,hit:hit);
impl AvatarFallback {
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        context: &AvatarContext,
        theme: &Theme,
        props: AvatarFallbackProps<'_>,
        content: impl for<'a> Fn(&mut DynChildren, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>
        + 'static,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        context.validate(ctx)?;
        Delay::validate(props.delay_source.map_or(props.delay, |s| s.get_val()))?;
        self.bindings.clear();
        self.delay_source = props.delay_source.cloned();
        self.context = Some(context.clone());
        // Presentation is live across the lifetime of an already-mounted fallback.
        // Replacing the theme source must not recreate caller-owned content.
        let tokens = self.tokens.clone();
        self.bindings
            .watch(&theme.tokens, move |value| tokens.set_if_changed(value));
        self.content.replace(Some(Rc::new(content)));
        let content = Rc::downgrade(&self.content);
        self.bindings.on_retire(move || {
            if let Some(content) = content.upgrade() {
                let retired = content.borrow_mut().take();
                drop(retired);
            }
        });
        self.automation_id
            .set_if_changed(props.automation_id.map(str::to_owned));
        self.delay
            .configure(props.delay_source.map_or(props.delay, |s| s.get_val()))?;
        let redraw = self.inner.get_base().get_redraw_signal();
        if let Some(source) = props.delay_source {
            let signal = redraw.clone();
            let delay = self.delay.clone();
            self.bindings.watch(source, move |value| {
                delay.cancel_superseded(value);
                signal.set(true);
            });
        }
        let root = context.root()?;
        let signal = redraw.clone();
        self.bindings.watch(&root.status, move |_| signal.set(true));
        redraw.set(true);
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
struct FallbackSurface {
    #[child]
    root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(State::new(None))]
    automation_id: State<Option<String>>,
    #[default(None)]
    applied_automation_revision: Option<u64>,
}
impl FallbackSurface {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Fallback)?);
        self.root
            .semantics_handle()
            .set_name_from_descendant_text(true);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let revision = self.automation_id.revision();
        if self.applied_automation_revision != Some(revision) {
            let semantics = self.root.semantics_handle();
            if let Some(id) = self.automation_id.get_ref().as_ref() {
                semantics.set_automation_id(id.clone());
            } else {
                semantics.clear_automation_id();
            }
            self.applied_automation_revision = Some(revision);
        }
        self.part.as_ref().unwrap().prepare(ctx)
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        tokens: &StateCell<Tokens>,
        automation_id: State<Option<String>>,
    ) -> gfx_ui::errors::Result<()> {
        self.automation_id = automation_id;
        let part = self.part.as_ref().unwrap();
        skin::install(ctx, &mut self.root, part, tokens)
    }
}
