//! Actual Tab navigation through native boxes with the same transforms as the browser oracle.
use gfx_ui_shadcn::{
    attachment::{AttachmentGroup, AttachmentTrigger, AttachmentTriggerProps},
    button::ButtonEvents,
    data::{Attributes, DataAttributes},
    gfx_ui::{
        automation::UiAutomation,
        build::Widget,
        elements::DynChildren,
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::{peniko::kurbo::Affine, taffy::LengthPercentageAuto},
        prelude::*,
        var::State,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    theme::Theme,
};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Plain,
    Translate,
    Compound,
    Area,
    Overflow,
}

const CASES: [Case; 5] = [
    Case::Plain,
    Case::Translate,
    Case::Compound,
    Case::Area,
    Case::Overflow,
];

impl Case {
    fn name(self) -> &'static str {
        match self {
            Self::Plain => "none",
            Self::Translate => "translate",
            Self::Compound => "compound",
            Self::Area => "area",
            Self::Overflow => "overflow",
        }
    }

    fn id(self, part: &str) -> String {
        format!("{}-{part}", self.name())
    }
}

pub fn direction() -> Option<LayoutDirection> {
    match std::env::var("SHADCN_CAPTURE_ATTACHMENT_GROUP_FOCUS").as_deref() {
        Ok("ltr") => Some(LayoutDirection::Ltr),
        Ok("rtl") => Some(LayoutDirection::Rtl),
        _ => None,
    }
}

pub fn configure(
    root: &DynChildren,
    theme: &Theme,
    direction: LayoutDirection,
) -> anyhow::Result<()> {
    let rtl = direction == LayoutDirection::Rtl;
    let sign = if rtl { -1. } else { 1. };
    for case in CASES {
        root.handle()
            .push_with::<AttachmentTrigger, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    AttachmentTriggerProps {
                        accessible_name: "Focus before the group",
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                button.automation_id(case.id("before"));
                button
                    .position(relative())
                    .inset(LengthPercentageAuto::auto())
                    .width(px(140.))
                    .height(px(22.));
                Ok(())
            })?;
        let theme = theme.clone();
        root.handle()
            .push_with::<LayoutDirectionProvider<AttachmentGroup>, _>(move |provider, ctx| {
                provider.configure(ctx, direction)?;
                let group = provider.root.as_mut();
                group.configure_with_theme(ctx, &theme)?;
                group.width(px(220.));
                group.automation_id(case.id("group"));
                for index in 0..3 {
                    group
                        .inner
                        .content
                        .handle()
                        .push_with::<DataAttributes<DynChildren>, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &State::new(Attributes::default().with("slot", "attachment")),
                            )?;
                            item.root.width(px(200.)).height(px(42.));
                            if index == 1 {
                                item.root.automation_id(case.id("middle"));
                            }
                            if index == 0 && case == Case::Area {
                                item.root
                                    .surface_mut()
                                    .translate(Affine::translate((230. * sign, 0.)));
                            } else if index == 2 && case == Case::Overflow {
                                item.root
                                    .surface_mut()
                                    .translate(Affine::translate((120. * sign, 0.)));
                            }
                            if index == usize::from(case == Case::Plain) {
                                item.root
                                    .handle()
                                    .push_with::<AttachmentTrigger, _>(move |button, ctx| {
                                        button.configure(
                                            ctx,
                                            AttachmentTriggerProps {
                                                accessible_name: "Open attachment",
                                                ..Default::default()
                                            },
                                            ButtonEvents::default(),
                                        )?;
                                        button.automation_id(case.id("target"));
                                        button
                                            .width(px(40.))
                                            .height(px(24.))
                                            .inset_top(px(6.))
                                            .inset_bottom(LengthPercentageAuto::auto());
                                        let absent = LengthPercentageAuto::auto();
                                        let present = LengthPercentageAuto::length(20.);
                                        let (left, right) = if rtl {
                                            (absent, present)
                                        } else {
                                            (present, absent)
                                        };
                                        button.inset_left(left).inset_right(right);
                                        let translation = Affine::translate((230. * sign, 0.));
                                        let transform = match case {
                                            Case::Translate => Some(translation),
                                            Case::Compound => Some(
                                                translation
                                                    * Affine::translate((20., 12.))
                                                    * Affine::scale_non_uniform(1.5, 1.)
                                                    * Affine::translate((-20., -12.)),
                                            ),
                                            _ => None,
                                        };
                                        if let Some(transform) = transform {
                                            button.root.surface_mut().translate(transform);
                                        }
                                        Ok(())
                                    })
                                    .map_err(anyhow::Error::from)?;
                            }
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })?;
    }
    Ok(())
}

pub async fn run(ui: UiAutomation, direction: LayoutDirection) -> anyhow::Result<()> {
    let rtl = direction == LayoutDirection::Rtl;
    for (case, ltr_left, width) in [
        (Case::Plain, 24., 40.),
        (Case::Translate, 42., 40.),
        (Case::Compound, 32., 60.),
        (Case::Area, 42., 40.),
        (Case::Overflow, 20., 40.),
    ] {
        ui.find_by_id(case.id("before")).await?.focus().await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let before = geometry(&ui, case, rtl).await?;
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id(case.id("target")).focused(true).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let after = geometry(&ui, case, rtl).await?;
        let left = if rtl {
            220. - ltr_left - width
        } else {
            ltr_left
        };
        let initial = if case == Case::Area { 208. } else { 0. };
        let settled = if case == Case::Overflow { 0. } else { 208. };
        anyhow::ensure!(
            (before[0] - initial).abs() < 0.05
                && after
                    .iter()
                    .zip([settled, left, width])
                    .all(|(&actual, expected)| (actual - expected).abs() < 0.05),
            "{} {direction:?}: before {:?}, after {:?}, expected offset {initial} -> {settled} and box ({left}, {width})",
            case.name(),
            before,
            after
        );
        println!(
            "{} {direction:?} Tab: {initial} -> {settled}, box ({left}, {width})",
            case.name()
        );
    }
    Ok(())
}

async fn geometry(ui: &UiAutomation, case: Case, rtl: bool) -> anyhow::Result<[f32; 3]> {
    let snapshot = ui.semantics_snapshot().await?;
    let bounds = |part| {
        let id = case.id(part);
        snapshot
            .unique_node_by_automation_id(&id)
            .map(|node| node.bounds)
            .ok_or_else(|| anyhow::anyhow!("Missing {id}"))
    };
    let group = bounds("group")?;
    // The fixed 200px item and 12px gap place the untransformed middle item at 212px.
    let middle_start = 212.;
    let middle = bounds("middle")?;
    let offset = if rtl {
        middle.x + middle.width - (group.x + group.width) + middle_start
    } else {
        group.x + middle_start - middle.x
    };
    let target = bounds("target")?;
    Ok([offset, target.x - group.x, target.width])
}
