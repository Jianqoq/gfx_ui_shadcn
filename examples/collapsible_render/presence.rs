use gfx_ui_shadcn::{
    collapsible::{
        CollapsibleContentPresence, CollapsibleContentProps, CollapsibleContentRenderProps,
        CollapsiblePanelSurface, CollapsibleRender, CollapsibleState, CollapsibleTrigger,
        CollapsibleTriggerProps,
    },
    data::Attributes,
    gfx_ui::{
        Color, Command,
        build::{BuildContext, Widget},
        elements::{DynSlot, Rect},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell},
    },
};
use std::{cell::RefCell, rc::Rc};

#[component(hierarchy:slot)]
struct AuthoredPanel {
    #[child]
    slot: DynSlot,
}

impl CollapsiblePanelSurface for AuthoredPanel {
    fn collapsible_slot_mut(&mut self) -> &mut DynSlot {
        &mut self.slot
    }
}

#[component(hierarchy:root {trigger})]
pub(super) struct Disclosure {
    #[child]
    root: CollapsibleRender<CollapsibleContentPresence>,
    #[child]
    trigger: CollapsibleTrigger,
}

impl Disclosure {
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        scenario: &str,
    ) -> anyhow::Result<()> {
        let mounts = StateCell::new(0i32);
        let report = mounts.clone();
        self.root
            .root
            .flex_direction(flex_row())
            .align_items(align_start())
            .gap(px(12.0))
            .semantic_role(SemanticRole::Region)
            .automation_id("root")
            .accessible_name("Disclosure")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(report.get_val().to_string())
            }));
        let attributes = State::new(Attributes::default().with("slot", "authored-root"));
        self.root.configure(
            ctx,
            &CollapsibleState::new(true),
            Default::default(),
            Some(&attributes),
        )?;
        let root = self.root.context();
        self.trigger.configure(
            ctx,
            &root,
            CollapsibleTriggerProps {
                accessible_name: Some("Toggle details"),
                ..Default::default()
            },
        )?;
        self.trigger
            .width(px(108.0))
            .height(px(36.0))
            .automation_id("toggle");
        self.trigger
            .content_mut()
            .surface_mut()
            .color(Color::rgb(220, 230, 244));

        let attributes = State::new(Attributes::default().with("slot", "authored-panel"));
        let current = Rc::new(RefCell::new(None));
        let reported = current.clone();
        self.root.root.configure::<AuthoredPanel, Rect>(
            ctx,
            &root,
            CollapsibleContentRenderProps {
                panel: CollapsibleContentProps {
                    keep_mounted: scenario == "parts-mounted-retained",
                    hidden_until_found: scenario == "parts-mounted-found",
                    ..Default::default()
                },
                attributes: Some(&attributes),
            },
            move |panel, _| {
                reported.replace(Some(panel.context()));
                let slot = &mut panel.content_mut().slot;
                slot.width(px(176.0))
                    .pad(px(8.0))
                    .flex_direction(flex_column())
                    .automation_id("panel")
                    .semantic_role(SemanticRole::Region)
                    .accessible_name("Panel");
                slot.surface_mut().color(Color::rgb(220, 230, 244));
                Ok(())
            },
            move |body, _| {
                mounts.set(mounts.get_val() + 1);
                body.height(px(32.0)).color(Color::rgb(182, 208, 237));
                Ok(())
            },
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("collapsible.reveal", "Reveal Panel", move |_| {
                let panel = current
                    .borrow()
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("Expected a mounted Panel"))?;
                anyhow::ensure!(panel.reveal()?, "Expected a retained searchable Panel");
                Ok(())
            }),
        )?;
        Ok(())
    }
}
