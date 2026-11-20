use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{
        ButtonGroup, ButtonGroupProps, ButtonGroupSeparator, ButtonGroupSeparatorRender,
        ButtonGroupState, Orientation,
    },
    data::{Attributes, DataAttributes},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    separator::SeparatorProps,
    theme::Theme,
};

pub const GROUP: &str = "test-group";
pub const AUTHORED: &str = "authored-divider";
pub const LABEL: &str = "authored-label";

#[derive(Clone)]
pub struct DividerState {
    phase: StateCell<u8>,
    axis: StateCell<Orientation>,
    attributes: State<Attributes>,
}
impl Default for DividerState {
    fn default() -> Self {
        Self {
            phase: StateCell::new(0),
            axis: StateCell::new(Orientation::Vertical),
            attributes: State::default(),
        }
    }
}
impl DividerState {
    pub fn select(&self, phase: u8) {
        let attributes = match phase {
            2 => Attributes::default().with("orientation", "vertical"),
            3 => Attributes::default().without("orientation"),
            _ => Attributes::default(),
        };
        self.axis.set_if_changed(if phase == 0 {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        });
        self.attributes.set_if_changed(attributes);
        self.phase.set_if_changed(phase);
    }

    fn advance(&self) {
        self.select((self.phase.get_val() + 1) % 4);
    }
}

#[component(hierarchy:root {group next})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: ButtonGroup,
    #[child]
    next: Button,
}

impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        orientation: Orientation,
        state: &DividerState,
    ) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(16.))
            .pad(px(20.));
        self.group.configure(
            theme,
            &ButtonGroupState {
                orientation: StateCell::new(orientation),
            },
            ButtonGroupProps::default(),
        );
        self.group.width(px(300.)).automation_id(GROUP);
        let group = self.group.handle();
        let add_button = |id, label| {
            let theme = theme.clone();
            group.push_with::<Button, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label,
                        variant: ButtonVariant::Outline,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                button.width(px(80.)).automation_id(id);
                Ok(())
            })
        };
        add_button("before", "Before")?;
        let t = theme.clone();
        group.push_with::<ButtonGroupSeparator, _>(move |rule, _| {
            rule.configure(&t, Default::default());
            rule.automation_id("default-divider");
            Ok(())
        })?;
        let t = theme.clone();
        let live = state.clone();
        group.push_with::<DataAttributes<ButtonGroupSeparator>, _>(move |rule, ctx| {
            rule.configure(ctx, &live.attributes)?;
            rule.root.configure_with_props(
                &t,
                SeparatorProps {
                    orientation_source: Some(&live.axis),
                    accessible_orientation: Some(Orientation::Vertical),
                    ..Default::default()
                },
            );
            rule.automation_id("live-divider");
            Ok(())
        })?;
        let t = theme.clone();
        let axis = state.axis.clone();
        group.push_with::<ButtonGroupSeparatorRender<DynChildren>, _>(move |rule, _| {
            rule.configure_with_props(
                &t,
                SeparatorProps {
                    orientation_source: Some(&axis),
                    ..Default::default()
                },
            );
            rule.root
                .width(px(48.))
                .height(px(22.))
                .semantic_role(SemanticRole::Group)
                .accessible_name("Custom divider")
                .automation_id(AUTHORED);
            rule.root.interaction_handle().set_focus_target(true);
            let color = t.tokens.get_val().foreground;
            rule.root
                .handle()
                .push_with::<Text, _>(move |text, _| {
                    text.text("Mid".to_owned())
                        .font_size(14.)
                        .line_height(20.)
                        .color(color)
                        .automation_id(LABEL);
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })?;
        add_button("after", "After")?;
        let next = state.clone();
        self.next.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Next layout",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                next.advance();
                Ok(())
            }),
        )?;
        let next = state.clone();
        self.root.register_command(
            ctx,
            &Command::new("divider.next", "Next layout", move |_| {
                next.advance();
                Ok(())
            }),
        )?;
        Ok(())
    }
}
