//! Conditional source fallback content has a fresh native lifetime after every hidden interval.
use super::{
    AvatarContainer, AvatarContext, AvatarFallbackProps, ImageLoadingStatus,
    media::Delay,
    parts::validate_container,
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
    elements::{DynChildren, DynMutationOutcome, DynMutationTicket, DynSlot},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    var::{State, StateCell},
};
use std::{cell::RefCell, rc::Rc};
type Content<W> = Rc<dyn for<'a> Fn(&mut W, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()>>;

pub type AvatarFallback = AvatarFallbackRender<DynChildren>;

/// Mounts the authored root when the fallback becomes visible.
#[derive(WidgetTrace)]
pub struct AvatarFallbackRender<W: AvatarContainer> {
    #[widget_trace]
    pub inner: Box<DynSlot>,
    owner: Owner,
    bindings: Bindings,
    delay: Rc<Delay>,
    delay_source: Option<gfx_ui::var::StateCell<Option<std::time::Duration>>>,
    context: Option<AvatarContext>,
    tokens: StateCell<Tokens>,
    content: Rc<RefCell<Option<Content<W>>>>,
    automation_id: State<Option<String>>,
    pending: Option<(bool, DynMutationTicket)>,
}
fn build<W: AvatarContainer>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<AvatarFallbackRender<W>>> {
    let mut inner = DynSlot::build(ctx)?;
    inner.width(pct(100.0)).height(pct(100.0));
    let owner = Owner::new(ctx, inner.as_ref(), "AvatarFallback")?;
    let delay = Rc::new(Delay::new(ctx, inner.as_ref())?);
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(AvatarFallbackRender {
        inner,
        owner,
        bindings,
        delay,
        delay_source: None,
        context: None,
        tokens: StateCell::new(Tokens::neutral(Mode::Light)),
        content: Rc::new(RefCell::new(None)),
        automation_id: State::new(None),
        pending: None,
    }))
}
fn before<W: AvatarContainer>(
    v: &mut AvatarFallbackRender<W>,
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
    // The window commits mutations outside this preparation call. A rejected
    // factory leaves the committed slot untouched, so only a live ticket can
    // stand in for its current contents.
    let target = match &v.pending {
        Some((target, ticket)) if matches!(ticket.outcome(), DynMutationOutcome::Pending) => {
            *target
        }
        _ => {
            v.pending = None;
            !v.inner.is_empty()
        }
    };
    if target != show {
        let ticket = if show {
            let content = v.content.clone();
            let tokens = v.tokens.clone();
            let automation_id = v.automation_id.clone();
            let (_, ticket) = v
                .inner
                .handle()
                .set_with::<FallbackSurface<W>, _>(move |surface, ctx| {
                    let factory = content.borrow().clone().ok_or_else(|| {
                        anyhow::anyhow!("Avatar fallback factory retired before mount")
                    })?;
                    surface.configure(ctx, &tokens, automation_id)?;
                    factory(&mut surface.root, ctx)
                })
                .map_err(anyhow::Error::from)?;
            ticket
        } else {
            v.inner.handle().clear().map_err(anyhow::Error::from)?
        };
        v.pending = Some((show, ticket));
    }
    v.inner.visible(show);
    v.inner.before_compute_layout(ctx, visible)
}
fn hit<W: AvatarContainer>(
    v: &AvatarFallbackRender<W>,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([<W: AvatarContainer>] AvatarFallbackRender<W> => DynSlot, build:build, before:before, hit:hit);
impl<W: AvatarContainer> AvatarFallbackRender<W> {
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        context: &AvatarContext,
        theme: &Theme,
        props: AvatarFallbackProps<'_>,
        content: impl for<'a> Fn(&mut W, &mut BuildContext<'a>) -> gfx_ui::errors::Result<()> + 'static,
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
struct FallbackSurface<W: AvatarContainer> {
    #[child]
    root: W,
    #[default(None)]
    part: Option<Part>,
    #[default(State::new(None))]
    automation_id: State<Option<String>>,
    #[default(None)]
    applied_automation_revision: Option<u64>,
}
impl<W: AvatarContainer> FallbackSurface<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        validate_container(ctx, self.root.as_mut())?;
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
        skin::install(ctx, self.root.avatar_children_mut(), part, tokens)
    }
}
