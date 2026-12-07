use super::{AccordionTriggerProps, control::TriggerControl};
use crate::{
    accordion::AccordionItemContext,
    bindings::Bindings,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    motion,
    style::{ControlColors, Style},
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    errors::Result,
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    semantics::SemanticRole,
    text::{TextAlign, TextAlignDirection, TextStyle, TextUnderline, TextWeight},
};
use std::num::NonZeroUsize;
// Lucide ChevronDown / ChevronUp, pinned 0.474.0. ISC notice: assets/ISC-Lucide.txt.
const DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
const UP: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 15-6-6-6 6"/></svg>"#;
#[component(hierarchy:header {button {surface {label content down up}}},initialize:initialize,prepare:prepare)]
pub(super) struct TriggerView {
    #[child]
    pub header: Rect,
    #[child]
    pub button: Rect,
    #[child]
    #[opacity]
    surface: Rect,
    #[child]
    label: Text,
    #[child]
    pub content: DynChildren,
    #[child]
    down: Svg,
    #[child]
    up: Svg,
    #[default(TriggerControl::default())]
    pub control: TriggerControl,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(Bindings::default())]
    direction_bindings: Bindings,
    #[default(None)]
    source_element: Option<crate::data::Provider>,
}
impl TriggerView {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.direction_bindings.attach(ctx, self.header.id())?;
        self.source_element = Some(crate::data::Provider::button(ctx, self.button.as_ref())?);
        // The source Trigger is position:relative and paints above ordinary flow siblings.
        // Its generated Header is the native peer boundary and contains only that Trigger;
        // ordering only the inner button cannot escape the Header's earlier paint group.
        self.header.paint_layer(1);
        // This is a real source <button>, independently of its ARIA role. Custom native
        // text must inherit passive button selection policy instead of stealing its focus.
        ctx.provide_text_selection_host(
            self.button.id(),
            Some(gfx_ui::elements::TextSelectionHost::Button),
        )?;
        let reading = use_layout_direction(ctx, self.button.as_ref())?;
        let source = reading.source();
        let flow = self
            .direction_bindings
            .cell([source.dependency()], move || {
                source.get_val().unwrap_or_default()
            });
        // Taffy's direction belongs to each layout node; a CSS ancestor declaration
        // must reach the real source wrappers without changing their topology.
        self.header.layout_direction(&flow);
        self.button.layout_direction(&flow);
        self.surface.layout_direction(&flow);
        self.content.layout_direction(&flow);
        let direction = flow.clone();
        ctx.provide_default_text_style(
            self.button.id(),
            self.direction_bindings
                .value([direction.dependency()], move || TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(20.0.into()),
                    weight: Some(TextWeight::MEDIUM),
                    // text-left is physical in the source, including under dir=rtl.
                    align: Some(TextAlign::Left),
                    align_direction: Some(match direction.get_val() {
                        crate::layout_direction::LayoutDirection::Ltr => TextAlignDirection::Ltr,
                        crate::layout_direction::LayoutDirection::Rtl => TextAlignDirection::Rtl,
                    }),
                    ..Default::default()
                }),
        )?;
        self.direction = Some(reading);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        item: &AccordionItemContext,
        props: AccordionTriggerProps<'_>,
        bindings: &Bindings,
        inherited_disabled: &gfx_ui::var::StateCell<bool>,
    ) -> Result<()> {
        item.validate(ctx)?;
        item.reading()?;
        let down = SvgDocument::parse(DOWN, theme.tokens.get_val().muted_foreground)?;
        let up = SvgDocument::parse(UP, theme.tokens.get_val().muted_foreground)?;
        let underline = TextUnderline::new(1.0, 1.0).map_err(anyhow::Error::from)?;
        self.drop_events(ctx)?;
        bindings.clear();
        self.drop_animations(ctx)?;
        let open = self.control.install(
            ctx,
            self.button.as_mut(),
            item,
            props.disabled,
            inherited_disabled,
            bindings,
        )?;
        self.source_element
            .as_ref()
            .unwrap()
            .bind_source_expanded(Some(&open));
        let disabled = &self.control.disabled;
        let focused = self.control.focused.clone();
        let tokens = theme.tokens.clone();
        let palette = bindings.cell([focused.dependency(), tokens.dependency()], move || {
            let t = tokens.get_val();
            let focused = focused.get_val();
            ControlColors {
                background: Color::TRANSPARENT,
                foreground: t.foreground,
                border: if focused { t.ring } else { Color::TRANSPARENT },
                ring: if focused {
                    alpha(t.ring, 0.5)
                } else {
                    Color::TRANSPARENT
                },
            }
        });
        // transition-all includes color, border-color and box-shadow. Animate the unfaded
        // palette once, then composite the independently animated disabled opacity over it.
        let colors = motion::bind(ctx, self.id(), bindings, palette.as_state(), &theme.motion);
        let focused = self.control.focused.clone();
        let focus_target = bindings.cell([focused.dependency()], move || {
            if focused.get_val() { 1.0 } else { 0.0 }
        });
        let focus = motion::bind(
            ctx,
            self.id(),
            bindings,
            focus_target.as_state(),
            &theme.motion,
        );
        let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
        let name = authored_name.unwrap_or(props.label);
        self.header
            .color(Color::TRANSPARENT)
            .flex_direction(flex_row())
            .semantic_role(SemanticRole::Heading)
            .semantic_heading_level(NonZeroUsize::new(3).unwrap())
            .accessible_name(name);
        // The generated h3 owns layout. The source button owns the HTML association.
        crate::label::LabelLink::use_native_reference(
            ctx,
            self.button.as_mut(),
            true,
            authored_name.is_some(),
        )?;
        self.button
            .semantics_handle()
            .set_name_from_descendant_text(props.has_custom_content);
        self.button
            .color(Color::TRANSPARENT)
            .flex_grow(1.0)
            .flex_basis(pct(0.0))
            .min_width(px(0.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .justify_content(justify_space_between())
            .border_widths(BorderWidths::all(1.0))
            .semantic_role(SemanticRole::Button)
            .accessible_name(name);
        let style = theme.style.clone();
        let padding = bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                10.0
            } else {
                16.0
            })
        });
        self.button.pad_top(&padding).pad_bottom(&padding);
        let style = theme.style.clone();
        let tokens = theme.tokens.clone();
        let radius = bindings.cell([style.dependency(), tokens.dependency()], move || {
            BorderRadius::all(
                tokens.get_val().radius
                    * if style.get_val() == Style::Nova {
                        1.0
                    } else {
                        0.8
                    },
            )
        });
        self.button.border_radius(&radius);
        self.surface
            .color(Color::TRANSPARENT)
            .flex_grow(1.0)
            .min_width(px(0.0))
            .flex_basis(pct(0.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .justify_content(justify_space_between());
        self.label
            .text(props.label.to_owned())
            .visible(!props.has_custom_content)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::MEDIUM)
            .min_width(px(0.0));
        let text = colors.clone();
        self.label
            .color(bindings.value([text.dependency()], move || {
                Brush::Solid(text.get_val().foreground)
            }));
        let hovered = self.control.hovered.clone();
        let unavailable = disabled.clone();
        self.label.underline(&bindings.cell(
            [hovered.dependency(), unavailable.dependency()],
            move || (hovered.get_val() && !unavailable.get_val()).then_some(underline),
        ));
        self.content
            .visible(props.has_custom_content)
            .flex_grow(1.0)
            .flex_basis(pct(0.0))
            .min_width(px(0.0));
        let tokens = theme.tokens.clone();
        let muted = bindings.cell([tokens.dependency()], move || {
            tokens.get_val().muted_foreground
        });
        self.down
            .document(down)
            .visible(&bindings.cell([open.dependency()], {
                let open = open.clone();
                move || !open.get_val()
            }));
        self.up.document(up).visible(&open);
        for icon in [&mut self.down, &mut self.up] {
            icon.width(px(16.0))
                .height(px(16.0))
                .flex_shrink(0.0)
                .margin_left(LengthPercentageAuto::auto())
                .current_color(&muted);
            icon.exclude_from_semantics();
        }
        let unavailable = disabled.clone();
        let opacity_target = bindings.cell([unavailable.dependency()], move || {
            if unavailable.get_val() { 0.5 } else { 1.0 }
        });
        let opacity = motion::bind(
            ctx,
            self.id(),
            bindings,
            opacity_target.as_state(),
            &theme.motion,
        );
        self.surface.opacity(&opacity);
        let paint = colors.clone();
        let fade = opacity.clone();
        self.button.border_color(
            bindings.value([paint.dependency(), fade.dependency()], move || {
                Brush::Solid(alpha(paint.get_val().border, fade.get_val()))
            }),
        );
        let p = focus.clone();
        let shadow = bindings.cell([p.dependency()], move || {
            let p = p.get_val();
            RectShadow::new(0.0, 0.0, 0.0)
                .outer()
                .spread(3.0 * p)
                .strength(if p == 0.0 { 0.0 } else { 1.0 })
        });
        let paint = colors.clone();
        let fade = opacity.clone();
        let brush = bindings.value([paint.dependency(), fade.dependency()], move || {
            Brush::Solid(alpha(paint.get_val().ring, fade.get_val()))
        });
        // A CSS ring is an outer shadow of the border box. An absolutely positioned border
        // child uses its parent's padding box and lost one pixel on every edge here. Reuse
        // the renderer's real knockout shadow instead, including the source spread transition.
        self.button.shadow(&shadow, brush);
        Ok(())
    }
}
