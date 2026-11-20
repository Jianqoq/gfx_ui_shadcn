use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{ButtonGroup, ButtonGroupProps, ButtonGroupState, Orientation},
    data::{Attributes, DataAttributes},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell, batch},
    },
    theme::Theme,
};

pub const GROUP: &str = "test-slots";
pub const NEXT: &str = "slots.next";

#[derive(Clone, Default)]
pub struct SlotState {
    index: StateCell<u8>,
    data: [State<Attributes>; 3],
}
impl SlotState {
    pub fn select(&self, index: u8) {
        let base = Attributes::default();
        let before = if index == 0 || index == 4 {
            base.clone()
        } else {
            base.clone().without("slot")
        };
        let middle = match index {
            2 => base.clone().with("slot", ""),
            3 => base.clone().with("slot", "button-group"),
            _ => base.clone(),
        };
        let after = if index == 4 {
            base.without("slot")
        } else {
            base
        };
        batch(|| {
            for (source, next) in self.data.iter().zip([before, middle, after]) {
                source.set_if_changed(next);
            }
            self.index.set_if_changed(index);
        });
    }

    fn advance(&self) {
        self.select((self.index.get_val() + 1) % 5);
    }
}

#[component(hierarchy:root {group next})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    pub group: ButtonGroup,
    #[child]
    next: Button,
}
impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        orientation: Orientation,
        state: &SlotState,
    ) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(20.))
            .gap(px(16.));
        self.group.configure(
            theme,
            &ButtonGroupState {
                orientation: StateCell::new(orientation),
            },
            ButtonGroupProps::default(),
        );
        self.group.width(px(250.)).automation_id(GROUP);
        let group = self.group.handle();
        let action = |id, label, attributes: State<Attributes>| {
            let theme = theme.clone();
            group.push_with::<DataAttributes<Button>, _>(move |element, ctx| {
                element.root.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label,
                        variant: ButtonVariant::Outline,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                element.configure(ctx, &attributes)?;
                element.width(px(80.)).automation_id(id);
                Ok(())
            })
        };
        action("before", "Before", state.data[0].clone())?;
        let attributes = state.data[1].clone();
        let muted = theme.tokens.get_val().muted;
        group.push_plain_with::<DataAttributes<Rect>, _>(move |marker, ctx| {
            marker.configure(ctx, &attributes)?;
            marker
                .width(px(20.))
                .height(px(16.))
                .semantic_role(SemanticRole::Group)
                .automation_id("middle");
            marker.root.color(muted);
            Ok(())
        })?;
        action("after", "After", state.data[2].clone())?;

        let next = state.clone();
        self.next.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Next slot",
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
            &Command::new(NEXT, "Next slot", move |_| {
                next.advance();
                Ok(())
            }),
        )?;
        Ok(())
    }
}
