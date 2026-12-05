//! Official Base Switch with both sizes and native keyboard/accessibility activation.
use crate::{
    bindings::Bindings,
    checkable::{self, CheckableEvents, CheckableState},
    data::{Attributes, Provider},
    form::{ButtonFormProps, ButtonType, FormButton},
    interaction::{ButtonAvailability, Control},
    label::LabelLink,
    layout_direction::{
        LayoutDirection, LayoutDirectionReading, use_layout_direction, use_rtl_variant,
    },
    motion,
    native_alias::native_alias,
    style::{ControlColors, Interaction, Style},
    theme::{Mode, Theme, Tokens, alpha},
};
mod activation;
mod attributes;

pub use crate::authored_link::AuthoredLink as SwitchRenderLink;

use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{DynChildren, Rect},
    errors::Result,
    hit_test::result::{BoxHitTestResult, HitTestEntry},
    input::CursorIcon,
    interaction::{ActivationKeys, PointerEvents, spatial_index::ClipRegion},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow, RectShadowLayer},
    semantics::{AssociatedLabelPolicy, SemanticRole},
    var::{State, StateCell},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchSize {
    #[default]
    Default,
    Sm,
}
impl SwitchSize {
    fn metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Default => (32.0, 18.4, 16.0),
            Self::Sm => (24.0, 14.0, 12.0),
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct SwitchProps<'a> {
    pub accessible_name: &'a str,
    pub size: SwitchSize,
}
/// The Switch recipe with its built-in root.
pub type Switch = SwitchRender<Rect>;

#[derive(Clone, Copy, Default)]
pub struct SwitchRenderProps<'a> {
    pub switch: SwitchProps<'a>,
    /// Apply the focus, activation and fieldset rules of a native button to the authored root.
    pub native_button: bool,
    /// The author's data attributes take precedence over the recipe attributes.
    pub attributes: Option<&'a State<Attributes>>,
    /// Native default for an authored button. The default kind is inert.
    pub form: ButtonFormProps<'a>,
    /// Replaces the root with anchor behavior and supplies its native navigation default.
    pub link: Option<&'a SwitchRenderLink<'a>>,
}

/// The authored widget owns the semantics, interaction and layout of the Switch.
#[component(hierarchy:root {surface {thumb} hit_target},initialize:initialize,prepare:prepare)]
pub struct SwitchRender<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[child]
    pub surface: Rect,
    #[child]
    pub thumb: Rect,
    #[child]
    hit_target: HitArea,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
    #[default(None)]
    attributes: Option<Provider>,
    #[default(StateCell::default())]
    disabled: StateCell<bool>,
    #[default(false)]
    anchor: bool,
    #[default(None)]
    model: Option<checkable::Model>,
    #[default(None)]
    inline_direction: Option<LayoutDirectionReading>,
    #[default(None)]
    rtl_variant: Option<LayoutDirectionReading>,
}
// The CSS pseudo-element uses a half-open border box. Rect's shape hit includes its
// trailing edge, so first apply the renderer's transform-aware layout-box test.
#[derive(WidgetTrace)]
struct HitArea {
    #[widget_trace]
    inner: Box<Rect>,
}
native_alias!([] HitArea => Rect, build:HitArea::build_area, before:HitArea::prepare_area, hit:HitArea::hit_area);
impl HitArea {
    fn build_area(ctx: &mut BuildContext) -> Result<Box<Self>> {
        Ok(Box::new(Self {
            inner: Rect::build(ctx)?,
        }))
    }

    fn prepare_area(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn hit_area(
        &self,
        hits: &mut BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> Result<bool> {
        if !self.inner.can_target_pointer_at(hits, point)
            || clip.is_some_and(|clip| !clip.region.contains_point(point.0, point.1))
            || !self.inner.box_hit_test(point)?
        {
            return Ok(false);
        }
        let base = self.inner.get_base();
        hits.add_for_input(
            HitTestEntry {
                target: self.inner.id(),
                position: point,
                cursor: base.get_cursor(),
            },
            base.is_enabled(),
        );
        Ok(true)
    }
}

fn colors(t: Tokens, interaction: Interaction, checked: bool, invalid: bool) -> ControlColors {
    let dark = t.mode == Mode::Dark;
    ControlColors {
        background: if checked {
            t.primary
        } else {
            alpha(t.input, if dark { 0.8 } else { 1.0 })
        },
        foreground: if !dark {
            t.background
        } else if checked {
            t.primary_foreground
        } else {
            t.foreground
        },
        border: if invalid {
            alpha(t.destructive, if dark { 0.5 } else { 1.0 })
        } else if interaction.focused && !interaction.disabled {
            t.ring
        } else {
            Color::TRANSPARENT
        },
        ring: if invalid {
            alpha(t.destructive, if dark { 0.4 } else { 0.2 })
        } else if interaction.focused && !interaction.disabled {
            alpha(t.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    }
}
impl Switch {
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: SwitchProps<'_>,
        events: CheckableEvents,
    ) -> Result<()> {
        self.configure_render(
            ctx,
            theme,
            state,
            SwitchRenderProps {
                switch: props,
                ..Default::default()
            },
            events,
        )
    }
}

impl<W: Widget + StyleExt + 'static> SwitchRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // Render the track and its exterior shadow as root decoration below caller content.
        self.surface
            .paint_layer(-1)
            .set_pointer_events(PointerEvents::None);
        // The artwork occupies the border box. The authored ::after starts at the inside
        // of that one-pixel border and extends 12/8px without enlarging the semantic root.
        self.hit_target
            .exclude_from_semantics()
            .position(absolute())
            .inset_left(px(-11.0))
            .inset_right(px(-11.0))
            .inset_top(px(-7.0))
            .inset_bottom(px(-7.0));
        self.root.interaction_handle().set_hover_when_disabled(true);
        self.control
            .observe_descendant_pointer(ctx, self.root.as_ref())?;
        self.attributes = Some(Provider::new(ctx, self.root.as_ref())?);
        self.model = Some(checkable::Model::new(ctx, self.root.as_ref())?);
        self.inline_direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.rtl_variant = Some(use_rtl_variant(ctx, self.thumb.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if self.disabled.get_val() {
            self.hit_target.cursor_icon(CursorIcon::NotAllowed);
        } else if self.anchor {
            self.hit_target.cursor_icon(CursorIcon::Pointer);
        } else {
            self.hit_target.clear_cursor_icon();
        }
        self.inline_direction.as_ref().unwrap().prepare(ctx)?;
        self.rtl_variant.as_ref().unwrap().prepare(ctx)?;
        self.model.as_ref().unwrap().prepare(ctx)
    }
    pub fn context(&self) -> checkable::CheckableContext {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure_render(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: SwitchRenderProps<'_>,
        events: CheckableEvents,
    ) -> Result<()> {
        let model = self.model.as_ref().unwrap();
        let attributes = self.attributes.as_ref().unwrap();
        attributes.validate(ctx)?;
        let anchor = props.link.is_some();
        let native_button = props.native_button && !anchor;
        let form =
            (native_button && props.form.button_type != ButtonType::Button).then_some(props.form);
        if let Some(form) = form {
            form.validate(ctx)?;
        }
        model.configure(ctx, state, StateCell::new(false), events)?;
        self.bindings.clear();
        self.disabled = state.disabled.clone();
        self.anchor = anchor;
        let availability = ButtonAvailability::new(
            &self.bindings,
            model.fieldset(),
            &state.disabled,
            native_button,
            false,
        );
        let form =
            form.map(|props| FormButton::new(ctx, self.id(), props, availability.disabled.clone()));
        let root = self.root.as_mut();
        checkable::install_semantics(root, state, props.switch.accessible_name);
        root.semantic_role(SemanticRole::Switch);
        // Base generates the reference only in the absence of an authored declaration.
        // Native button roots instead use their host-language labels as fallback names.
        root.semantics_handle()
            .set_associated_label_policy(if native_button {
                AssociatedLabelPolicy::NativeFallback
            } else {
                AssociatedLabelPolicy::GeneratedReference
            });
        LabelLink::use_generated_reference(ctx, root, !native_button)?;
        if let Some(link) = props.link {
            root.semantic_url(link.href);
            let semantics = root.semantics_handle();
            self.bindings.on_retire(move || semantics.clear_url());
        }
        let keys = match (native_button, anchor) {
            (true, _) => ActivationKeys::EnterAndSpace,
            (false, true) => ActivationKeys::Enter,
            (false, false) => ActivationKeys::None,
        };
        let mut writer = ctx.replace_widget_event_bindings(root, &mut self.events)?;
        self.control.install_button(
            root,
            &mut writer,
            &self.bindings,
            &availability,
            keys,
            false,
        );
        root.interaction_handle()
            .set_enter_activation_repeats(native_button || anchor);
        activation::Click {
            context: model.context(),
            disabled: availability.disabled.clone(),
            read_only: state.read_only.clone(),
        }
        .install(root, &mut writer, keys);
        if let Some(link) = props.link {
            let href = link.href.to_owned();
            let navigate = link.navigate.clone();
            writer.set_activation_default(move |event| navigate(&href, event));
        } else if let Some(button) = form {
            writer.set_activation_default(move |event| button.activate(event));
        }
        drop(writer);
        availability.install_with_disabled_clicks(root, &self.bindings, !native_button);
        root.interaction_handle()
            .set_descendant_click_activation(true);
        attributes::bind(ctx, attributes, &self.bindings, props, state)?;
        let (width, height, thumb) = props.switch.size.metrics();
        root.width(px(width))
            .height(px(height))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center());
        let direction = self.inline_direction.as_ref().unwrap().source();
        let flow = self.bindings.cell([direction.dependency()], move || {
            direction.get_val().unwrap_or_default()
        });
        self.surface
            .layout_direction(&flow)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .border_radius(BorderRadius::all(height / 2.0))
            .border_widths(BorderWidths::all(1.0));
        let style = theme.style.clone();
        self.surface.shadows(self.bindings.value(
            [style.dependency()],
            move || match style.get_val() {
                Style::Nova => Vec::new(),
                Style::Vega => vec![RectShadowLayer::new(
                    RectShadow::new(0., 1., 1.).outer().strength(0.05),
                    Color::BLACK,
                )],
            },
        ));
        let tokens = theme.tokens.clone();
        let interaction = self.control.state.clone();
        let checked = state.checked.clone();
        let invalid = state.invalid.clone();
        let palette = self.bindings.cell(
            [
                tokens.dependency(),
                interaction.dependency(),
                checked.dependency(),
                invalid.dependency(),
            ],
            move || {
                colors(
                    tokens.get_val(),
                    interaction.get_val(),
                    checked.get_val(),
                    invalid.get_val(),
                )
            },
        );
        let track = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            palette.as_state(),
            &theme.motion,
        );
        let paint = |pick: fn(ControlColors) -> Color| {
            let p = track.clone();
            self.bindings
                .value([p.dependency()], move || Brush::Solid(pick(p.get_val())))
        };
        let ring_width = self.bindings.cell([track.dependency()], {
            let track = track.clone();
            move || {
                if track.get_val().ring.a == 0 {
                    0.0
                } else {
                    3.0
                }
            }
        });
        self.surface
            .color(paint(|p| p.background))
            .border_color(paint(|p| p.border))
            .ring(&ring_width, paint(|p| p.ring));
        self.thumb
            .width(px(thumb))
            .height(px(thumb))
            .flex_shrink(0.0)
            .border_radius(BorderRadius::all(thumb / 2.0))
            .color(self.bindings.value([palette.dependency()], move || {
                Brush::Solid(palette.get_val().foreground)
            }));
        let checked = state.checked.clone();
        let rtl = self.rtl_variant.as_ref().unwrap().source();
        let offset = self
            .bindings
            .cell([checked.dependency(), rtl.dependency()], move || {
                // The flex row's inline start is inherited. The installed rtl: rule
                // separately switches the sign of the checked physical translation.
                match (checked.get_val(), rtl.get_val()) {
                    (false, _) => 0.0,
                    (true, Some(LayoutDirection::Rtl)) => 2.0 - thumb,
                    (true, _) => thumb - 2.0,
                }
            });
        let displacement = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            offset.as_state(),
            &theme.motion,
        );
        self.thumb
            .translate(&self.bindings.cell([displacement.dependency()], move || {
                gfx_ui::lib::peniko::kurbo::Affine::translate((
                    f64::from(displacement.get_val()),
                    0.0,
                ))
            }));
        let disabled = state.disabled.clone();
        let opacity = self.bindings.cell([disabled.dependency()], move || {
            if disabled.get_val() { 0.5 } else { 1.0 }
        });
        let presented_opacity = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            opacity.as_state(),
            &theme.motion,
        );
        // CSS fades the root as one paint group, including the track, exterior ring and
        // caller-owned content. Keep the original transition as the group's scalar source.
        self.root.bind_subtree_opacity(Some(&presented_opacity))?;
        Ok(())
    }
}

impl<W: Widget + StyleExt + 'static> Drop for SwitchRender<W> {
    fn drop(&mut self) {
        self.bindings.clear();
        if let Some(model) = &self.model {
            model.retire();
        }
    }
}
impl<W: Widget + StyleExt + 'static> crate::form::FormControl for SwitchRender<W> {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<crate::form::Control> {
        self.model.as_ref().unwrap().form_control(ctx)
    }
}

#[cfg(test)]
mod tests;
