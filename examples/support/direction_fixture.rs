//! Real native direction providers, nested reset, portal context and keyboard consumers.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    direction::{Direction, DirectionProvider, DirectionReading, DirectionScope, use_direction},
    gfx_ui::{
        self,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::peniko::kurbo::Affine,
        macros::component,
        prelude::*,
        text::TextWeight,
        var::{State, StateCell},
    },
    radio_group::{
        RadioGroup, RadioGroupEvents, RadioGroupItem, RadioGroupItemProps, RadioGroupItemState,
        RadioGroupProps, RadioGroupState,
    },
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme},
    toggle::{ToggleEvents, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState},
};
fn text(text: &mut Text, theme: &Theme, label: &str, weight: TextWeight) {
    text.text(label.to_owned())
        .family(FONT_FAMILY)
        .font_size(14.0)
        .line_height(20.0)
        .weight(weight)
        .color(theme.tokens.get_val().foreground);
}
#[component(hierarchy:root {label value},initialize:initialize,prepare:prepare)]
struct Probe {
    #[child]
    root: Rect,
    #[child]
    label: Text,
    #[child]
    value: Text,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(State::new(String::new()))]
    status: State<String>,
    #[default(None)]
    rendered: Option<Direction>,
}
impl Probe {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction = Some(use_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let direction = self.direction.as_ref().unwrap();
        direction.prepare(ctx)?;
        let value = direction.source().get_val();
        if self.rendered != Some(value) {
            self.status.set(
                if value == Direction::Rtl {
                    "rtl"
                } else {
                    "ltr"
                }
                .into(),
            );
            self.rendered = Some(value);
        }
        Ok(())
    }
    fn configure(&mut self, theme: &Theme, id: &str, label: &str) {
        self.root
            .flex_direction(flex_row())
            .gap(px(12.0))
            .height(px(20.0))
            .automation_id(id)
            .semantic_value(&self.status);
        text(&mut self.label, theme, label, TextWeight::NORMAL);
        text(&mut self.value, theme, "", TextWeight::NORMAL);
        self.value.text(&self.status);
    }
}

// The source creates a small window-level portal, not a modal/full-window pointer surface.
#[component(hierarchy:root {content},initialize:initialize)]
struct PortalProbe {
    #[child]
    root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    content: Probe,
    #[default(StateCell::new(Affine::IDENTITY))]
    placement: StateCell<Affine>,
}
impl PortalProbe {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(0.0))
            .height(px(0.0));
        self.content
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(592.0))
            .height(px(20.0));
        self.content.root.translate(&self.placement);
        let owner = self.root.id();
        let placement = self.placement.clone();
        self.root.on_mounted(ctx, move |e| {
            if let Some((x, y)) = e.global_pos(owner) {
                placement.set_if_changed(Affine::translate((
                    24.0 - f64::from(x),
                    552.0 - f64::from(y),
                )));
            }
            Ok(())
        });
        let placement = self.placement.clone();
        self.root.on_pos_update(ctx, move |e| {
            if let Some((x, y)) = e.global_pos(owner) {
                placement.set_if_changed(Affine::translate((
                    24.0 - f64::from(x),
                    552.0 - f64::from(y),
                )));
            }
            Ok(())
        });
        Ok(())
    }
}

#[component(hierarchy:root {radio label})]
struct RadioRow {
    #[child]
    root: Rect,
    #[child]
    radio: RadioGroupItem,
    #[child]
    label: Text,
}
#[component(hierarchy:root {inherited nested toggles radios portal})]
struct Scope {
    #[child]
    root: Rect,
    #[child]
    inherited: Probe,
    #[child]
    nested: DirectionProvider<Probe>,
    #[child]
    toggles: ToggleGroup,
    #[child]
    radios: RadioGroup,
    #[child]
    portal: PortalProbe,
}
impl Scope {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_column())
            .gap(px(12.0))
            .automation_id("scope");
        self.inherited.configure(theme, "inherited", "Inherited");
        self.nested
            .root
            .configure(theme, "nested", "Nested default");
        self.toggles.configure(
            theme,
            &ToggleGroupState {
                value: State::new(vec!["b".into()]),
                ..Default::default()
            },
            ToggleGroupProps {
                accessible_name: Some("Context toggles"),
                variant: Some(ToggleVariant::Outline),
                spacing: 0.0,
                ..Default::default()
            },
            ToggleGroupEvents::default(),
        )?;
        self.toggles.automation_id("toggles");
        for (key, label) in [("a", "A"), ("b", "B"), ("c", "C")] {
            let theme = theme.clone();
            self.toggles
                .handle()
                .push_with(key, move |item, ctx| {
                    item.configure(
                        ctx,
                        &theme,
                        &ToggleState::default(),
                        ToggleProps {
                            label,
                            ..Default::default()
                        },
                        ToggleEvents::default(),
                    )?;
                    item.automation_id(format!("toggle-{key}"));
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        self.radios.configure(
            ctx,
            theme,
            &RadioGroupState::new(Some("b".to_owned())),
            RadioGroupProps {
                accessible_name: Some("Context radios"),
                ..Default::default()
            },
            RadioGroupEvents::default(),
        )?;
        self.radios.automation_id("radios");
        let context = self.radios.context();
        for (key, label) in [("a", "A"), ("b", "B"), ("c", "C")] {
            let theme = theme.clone();
            let context = context.clone();
            self.radios
                .handle()
                .push_with::<RadioRow, _>(move |row, ctx| {
                    row.root
                        .flex_direction(flex_row())
                        .align_items(align_center())
                        .gap(px(8.0))
                        .height(px(20.0));
                    row.radio.configure(
                        ctx,
                        &theme,
                        &RadioGroupItemState::default(),
                        RadioGroupItemProps {
                            group: Some(&context),
                            accessible_name: Some(if key == "a" {
                                "Radio A"
                            } else if key == "b" {
                                "Radio B"
                            } else {
                                "Radio C"
                            }),
                            ..RadioGroupItemProps::new(key.into())
                        },
                    )?;
                    row.radio.automation_id(format!("radio-{key}"));
                    text(&mut row.label, &theme, label, TextWeight::NORMAL);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        self.portal.content.configure(theme, "portal", "Portal");
        Ok(())
    }
}
#[component(hierarchy:root {heading toggle outside scope sibling note},initialize:initialize,prepare:prepare)]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    toggle: Button,
    #[child]
    outside: Probe,
    #[child]
    scope: DirectionProvider<Scope>,
    #[child]
    sibling: DirectionProvider<Probe>,
    #[child]
    note: Text,
    #[default(None)]
    fragment: Option<DirectionScope>,
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(scope) = &self.fragment {
            scope.prepare(ctx)?;
        }
        Ok(())
    }
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        let direction = StateCell::new(Direction::Rtl);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        text(
            &mut self.heading,
            &theme,
            "Direction context",
            TextWeight::MEDIUM,
        );
        self.heading.font_size(16.0).line_height(24.0);
        let change = direction.clone();
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle direction",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                change.set(if change.get_val() == Direction::Ltr {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                });
                Ok(())
            }),
        )?;
        self.toggle
            .align_self(Some(align_start()))
            .automation_id("toggle");
        self.outside
            .configure(&theme, "outside", "Outside provider");
        if std::env::var_os("SHADCN_DIRECTION_FRAGMENT").is_some() {
            let scope = DirectionScope::new(ctx, self.root.as_ref())?;
            scope.configure(ctx, Some(&direction))?;
            scope.add_root(ctx, self.scope.root.inherited.as_ref())?;
            scope.add_root(ctx, self.scope.root.nested.as_ref())?;
            scope.add_root(ctx, self.scope.root.toggles.as_ref())?;
            scope.add_root(ctx, self.scope.root.radios.as_ref())?;
            scope.add_root(ctx, self.scope.root.portal.as_ref())?;
            self.fragment = Some(scope);
        } else {
            self.scope.configure(ctx, Some(&direction))?;
        }
        self.scope.root.configure(ctx, &theme)?;
        self.sibling
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))?;
        self.sibling
            .root
            .configure(&theme, "sibling", "Sibling provider");
        text(
            &mut self.note,
            &theme,
            "Context affects interaction; layout stays LTR.",
            TextWeight::NORMAL,
        );
        self.note.color(theme.tokens.get_val().muted_foreground);
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
