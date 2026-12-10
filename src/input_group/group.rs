//! The actual caller-owned group root supplies border, state aggregation and layout.
use crate::input_group_context::{Kind, Part, Scope, Structure};
use crate::{
    button_group::{ButtonGroupItem, ButtonGroupMember},
    data::{Attributes, Provider},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    style::{ControlColors, Style},
    theme::{Mode, Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    semantics::SemanticRole,
    var::State,
};
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct InputGroup {
    #[child]
    #[opacity]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    group: Option<ButtonGroupItem>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl InputGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Group)?);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_recipe(ctx, theme, false)
    }
    pub(crate) fn configure_command(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_recipe(ctx, theme, true)
    }
    fn configure_recipe(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        command: bool,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        part.bind_scope_source(&gfx_ui::var::StateCell::new(Scope::default()));
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(Attributes::default().with("slot", "input-group")),
        )?;
        let b = &part.bindings;
        let facts = part.facts();
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        self.root
            .width(pct(100.0))
            .min_width(px(0.0))
            .align_items(align_center())
            // CSS order stays relative to the inline axis. Keep structural order for Tab.
            .layout_direction(&direction.flow(b))
            .semantic_role(SemanticRole::Group);
        let f = facts.clone();
        self.root.flex_direction(&b.cell([f.dependency()], move || {
            if f.get_val().block_start || f.get_val().block_end {
                flex_column()
            } else {
                flex_row()
            }
        }));
        let f = facts.clone();
        let style = theme.style.clone();
        self.root
            .height(&b.cell([f.dependency(), style.dependency()], move || {
                let f = f.get_val();
                if command {
                    taffy::Dimension::length(32.)
                } else if f.textarea || f.block_start || f.block_end {
                    taffy::Dimension::auto()
                } else {
                    taffy::Dimension::length(
                        if f.combobox_direct || style.get_val() == Style::Nova {
                            32.0
                        } else {
                            36.0
                        },
                    )
                }
            }));
        // These are the pinned content > input-group rules, not ancestor-wide offsets.
        let f = facts.clone();
        let margin = b.cell([f.dependency()], move || {
            taffy::LengthPercentageAuto::length(if f.get_val().combobox_direct { 4. } else { 0. })
        });
        self.root
            .margin_left(&margin)
            .margin_right(&margin)
            .margin_top(&margin)
            .margin_bottom(px(0.));
        let f = facts.clone();
        let style = theme.style.clone();
        self.root
            .surface_mut()
            .opacity(&b.cell([f.dependency(), style.dependency()], move || {
                if !command && style.get_val() == Style::Nova && f.get_val().disabled {
                    0.5
                } else {
                    1.0
                }
            }));
        let f = facts.clone();
        let t = theme.tokens.clone();
        let style = theme.style.clone();
        let colors = b.cell(
            [f.dependency(), t.dependency(), style.dependency()],
            move || {
                let t = t.get_val();
                if command {
                    command_palette(t)
                } else {
                    palette(t, style.get_val(), f.get_val())
                }
            },
        );
        let c = colors.clone();
        self.root
            .surface_mut()
            .color(b.value([c.dependency()], move || {
                Brush::Solid(c.get_val().background)
            }));
        let c = colors.clone();
        let surface = self.root.surface_mut();
        if let Some(group) = &self.group {
            // The actual InputGroup root is the direct data-slot. Its nested editor
            // already delegates the border and keyboard focus ring to this surface.
            surface.border_widths(&group.border_widths(b, 1.0));
        } else {
            surface.border_widths(BorderWidths::all(1.0));
        }
        surface.border_color(b.value([c.dependency()], move || Brush::Solid(c.get_val().border)));
        let c = colors.clone();
        self.root.surface_mut().ring(
            3.0,
            b.value([c.dependency()], move || Brush::Solid(c.get_val().ring)),
        );
        let t = theme.tokens.clone();
        let style = theme.style.clone();
        let radius = b.cell([t.dependency(), style.dependency()], move || {
            BorderRadius::all(
                t.get_val().radius
                    * if command || style.get_val() == Style::Nova {
                        1.0
                    } else {
                        0.8
                    },
            )
        });
        let radius = if let Some(group) = &self.group {
            group.radius(b, &radius, false)
        } else {
            radius
        };
        self.root.surface_mut().border_radius(&radius);
        let style = theme.style.clone();
        let f = facts.clone();
        self.root.surface_mut().shadow(
            &b.cell([style.dependency(), f.dependency()], move || {
                RectShadow::new(0.0, 1.0, 1.0).outer().strength(
                    if !command && style.get_val() == Style::Vega && !f.get_val().combobox_direct {
                        1.0
                    } else {
                        0.0
                    },
                )
            }),
            Color::rgba(0, 0, 0, 0.05),
        );
        Ok(())
    }
}

impl ButtonGroupMember for InputGroup {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
}

fn command_palette(t: Tokens) -> ControlColors {
    // CommandInput supplies the separate background surface underneath this border.
    ControlColors {
        background: Color::TRANSPARENT,
        border: alpha(t.input, 0.3),
        foreground: t.foreground,
        ring: Color::TRANSPARENT,
    }
}

fn palette(t: Tokens, style: Style, f: Structure) -> ControlColors {
    let dark = t.mode == Mode::Dark;
    ControlColors {
        background: if f.disabled && style == Style::Nova {
            alpha(t.input, if dark { 0.8 } else { 0.5 })
        } else if dark || f.combobox_direct {
            alpha(t.input, 0.3)
        } else {
            Color::TRANSPARENT
        },
        foreground: t.foreground,
        border: if f.invalid {
            t.destructive
        } else if f.focused {
            t.ring
        } else if f.combobox && f.focus_within {
            // The installed ancestor rule has lower specificity than the descendant rules.
            // Native default parent borders use the shared theme border token.
            t.border
        } else if f.combobox_direct {
            alpha(t.input, 0.3)
        } else {
            t.input
        },
        ring: if f.invalid {
            alpha(t.destructive, if dark { 0.4 } else { 0.2 })
        } else if f.focused {
            alpha(t.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    #[test]
    fn command_border_keeps_its_own_translucent_layer() {
        for (mode, edge) in [(Mode::Light, 77), (Mode::Dark, 11)] {
            let colors = command_palette(Tokens::neutral(mode));
            assert_eq!(colors.background, Color::TRANSPARENT);
            assert_eq!(colors.border.a, edge);
            assert_eq!(colors.ring, Color::TRANSPARENT);
        }
    }
    #[test]
    fn combobox_ancestor_preserves_higher_specificity_control_and_invalid_rules() {
        // A failed-first native test found an unconditional suppression here. The actual
        // installed source retains its more-specific :has(...) rules inside this ancestor.
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/input-group-focus-browser.json"
        ))
        .unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for (file, hash) in oracle["sources"].as_object().unwrap() {
            assert_eq!(
                format!(
                    "{:x}",
                    Sha256::digest(std::fs::read(root.join(file)).unwrap())
                ),
                hash.as_str().unwrap(),
                "{file}"
            );
        }
        let mut states = 0;
        for scene in oracle["reports"].as_array().unwrap() {
            let mode = if scene["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            };
            let style = if scene["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let t = Theme::new(mode, style).tokens.get_val();
            for phase in scene["phases"].as_array().unwrap() {
                let state = &phase["state"];
                let f = Structure {
                    combobox: true,
                    focus_within: state["focusWithin"].as_bool().unwrap(),
                    focused: state["controlFocus"].as_bool().unwrap(),
                    invalid: scene["name"] == "invalid",
                    ..Default::default()
                };
                let colors = palette(t, style, f);
                let expected = state["borderRgba"].as_array().unwrap();
                let expected_alpha = expected[3].as_f64().unwrap();
                assert!((f64::from(colors.border.a) - expected_alpha).abs() <= 1.0);
                // Browser canvas bytes are unpremultiplied; at 10% alpha one coverage bit
                // becomes a ten-level RGB change. Compare the actual premultiplied color.
                for (actual, expected) in [colors.border.r, colors.border.g, colors.border.b]
                    .into_iter()
                    .zip(&expected[..3])
                {
                    let actual = f64::from(actual) * f64::from(colors.border.a) / 255.0;
                    let expected = expected.as_f64().unwrap() * expected_alpha / 255.0;
                    assert!((actual - expected).abs() <= 2.0, "{scene:?} / {phase:?}");
                }
                assert_eq!(
                    colors.ring.a > 0,
                    state["hasRing"].as_bool().unwrap(),
                    "{phase:?}"
                );
                states += 1;
            }
        }
        assert_eq!(states, 28);
    }
}
