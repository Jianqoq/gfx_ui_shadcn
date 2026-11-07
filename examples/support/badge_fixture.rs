//! Native acceptance of the same authored parts and render roots as the installed browser scene.
use gfx_ui_shadcn::{
    badge::{
        Badge, BadgeIcon, BadgeIconEdge, BadgeProps, BadgeRender, BadgeRenderProps, BadgeVariant,
    },
    data::{Attributes, DataAttributes},
    gfx_ui::{
        Brush, Color,
        build::{BuildContext, Widget},
        elements::{DynChildren, DynChildrenHandle, Rect, Svg, Text},
        input::CursorIcon,
        interaction::ActivationKeys,
        layout::StyleExt,
        lib::taffy::Direction,
        prelude::*,
        semantics::SemanticRole,
        text::TextStyle,
        var::{State, StateCell},
    },
    prose::TextNode,
    theme::Theme,
};

pub const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="M12 2 22 12 12 22 2 12z"/></svg>"#;
pub const VARIANTS: [(&str, BadgeVariant); 6] = [
    ("default", BadgeVariant::Default),
    ("secondary", BadgeVariant::Secondary),
    ("destructive", BadgeVariant::Destructive),
    ("outline", BadgeVariant::Outline),
    ("ghost", BadgeVariant::Ghost),
    ("link", BadgeVariant::Link),
];

pub struct LiteralCase {
    pub id: String,
    pub label: String,
    pub icon: bool,
    pub composed: bool,
}

pub fn literal_cases() -> Vec<LiteralCase> {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/badge-literal-cases.json"
    ))
    .unwrap();
    cases
        .into_iter()
        .map(|case| LiteralCase {
            id: case["id"].as_str().unwrap().to_owned(),
            label: case["label"].as_str().unwrap().to_owned(),
            icon: case["icon"].as_bool().unwrap(),
            composed: case["composed"].as_bool().unwrap_or_default(),
        })
        .collect()
}

#[derive(Clone)]
pub struct SceneState {
    pub activations: StateCell<u32>,
    live_variant: StateCell<BadgeVariant>,
    live_invalid: StateCell<bool>,
    live_attrs: State<Attributes>,
    live_theme: Theme,
    default_radius: f32,
}

impl SceneState {
    pub fn new(theme: &Theme) -> Self {
        let tokens = theme.tokens.get_val();
        Self {
            activations: StateCell::new(0),
            live_variant: StateCell::new(BadgeVariant::Outline),
            live_invalid: StateCell::new(true),
            live_attrs: State::new(Attributes::default().with("icon", "inline-end")),
            live_theme: Theme {
                tokens: StateCell::new(tokens),
                ..theme.clone()
            },
            default_radius: tokens.radius,
        }
    }

    pub fn switch_live(&self) {
        let compact = self.live_variant.get_val() == BadgeVariant::Outline;
        self.live_variant.set(if compact {
            BadgeVariant::Destructive
        } else {
            BadgeVariant::Outline
        });
        self.live_invalid.set(!compact);
        let mut tokens = self.live_theme.tokens.get_val();
        tokens.radius = if compact { 3.0 } else { self.default_radius };
        self.live_theme.tokens.set(tokens);
        self.live_attrs.set(if compact {
            Attributes::default()
        } else {
            Attributes::default().with("icon", "inline-end")
        });
    }
}

fn row(
    root: &DynChildrenHandle,
    build: impl FnOnce(
        &DynChildrenHandle,
        &mut BuildContext,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()>
    + 'static,
) -> anyhow::Result<()> {
    root.push_with::<DynChildren, _>(move |row, ctx| {
        row.flex_direction(flex_row())
            .align_items(align_start())
            .gap(px(16.0));
        build(&row.handle(), ctx)
    })?;
    Ok(())
}

#[derive(Clone, Copy, Default)]
enum Host {
    #[default]
    Span,
    Anchor,
    Placeholder,
    Invalid,
    Button,
}

#[derive(Clone, Copy, Default)]
struct Sample {
    id: &'static str,
    label: &'static str,
    variant: BadgeVariant,
    host: Host,
    icons: &'static [(&'static str, BadgeIconEdge)],
    rtl: bool,
}

fn append(
    parent: &DynChildrenHandle,
    theme: &Theme,
    state: &SceneState,
    spec: Sample,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let theme = theme.clone();
    let state = state.clone();
    parent
        .push_with::<BadgeRender, _>(move |badge, ctx| {
            let invalid = StateCell::new(matches!(spec.host, Host::Invalid));
            let live = spec.id == "live";
            badge.configure(
                ctx,
                if live { &state.live_theme } else { &theme },
                BadgeRenderProps {
                    variant: spec.variant,
                    variant_source: live.then_some(&state.live_variant),
                    invalid: Some(if live { &state.live_invalid } else { &invalid }),
                    anchor: matches!(spec.host, Host::Anchor | Host::Placeholder),
                },
            )?;
            if spec.rtl {
                badge.root.layout_direction(Direction::Rtl);
            }
            if spec.id == "clipped" {
                badge.root.width(px(80.0));
            }
            badge.automation_id(spec.id);
            match spec.host {
                Host::Anchor | Host::Button => {
                    let anchor = matches!(spec.host, Host::Anchor);
                    let root = badge.root.as_mut();
                    root.semantic_role(if anchor {
                        SemanticRole::Link
                    } else {
                        SemanticRole::Button
                    })
                    .accessible_name(spec.label)
                    .activation_keys(if anchor {
                        ActivationKeys::Enter
                    } else {
                        ActivationKeys::EnterAndSpace
                    });
                    root.interaction_handle().set_focus_target(true);
                    if anchor {
                        root.semantic_url(format!("#{}", spec.label))
                            .cursor_icon(CursorIcon::Pointer);
                    }
                    let state = state.clone();
                    root.on_activated(ctx, move |_| {
                        state.activations.set(state.activations.get_val() + 1);
                        if !anchor {
                            state.switch_live();
                        }
                        Ok(())
                    });
                }
                Host::Invalid => badge.root.interaction_handle().set_focus_target(true),
                Host::Span | Host::Placeholder => {}
            }

            let children = badge.root.handle();
            if live {
                let attrs = state.live_attrs.clone();
                children
                    .push_with::<DataAttributes<Rect>, _>(move |marker, ctx| {
                        marker.configure(ctx, &attrs)?;
                        marker.root.automation_id("live-marker").visible(false);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
            for &(id, edge) in spec
                .icons
                .iter()
                .filter(|(_, edge)| *edge != BadgeIconEdge::End)
            {
                append_icon(&children, id, edge)?;
            }
            children
                .push_with::<Text, _>(move |label, _| {
                    label
                        .text(spec.label.to_owned())
                        .automation_id(format!("{}-label", spec.id));
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            for &(id, edge) in spec
                .icons
                .iter()
                .filter(|(_, edge)| *edge == BadgeIconEdge::End)
            {
                append_icon(&children, id, edge)?;
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

fn append_icon(
    parent: &DynChildrenHandle,
    id: &'static str,
    edge: BadgeIconEdge,
) -> anyhow::Result<()> {
    match edge {
        BadgeIconEdge::Unmarked => {
            parent.push_with::<Svg, _>(move |icon, _| {
                icon.width(px(24.0)).height(px(16.0)).automation_id(id);
                icon.data(ICON)?;
                Ok(())
            })?;
        }
        BadgeIconEdge::Start => {
            parent.push_with::<DataAttributes<Svg>, _>(move |icon, ctx| {
                icon.configure(
                    ctx,
                    &State::new(Attributes::default().with("icon", "inline-start")),
                )?;
                icon.root.automation_id(id);
                icon.root.data(ICON)?;
                Ok(())
            })?;
        }
        BadgeIconEdge::End => {
            parent.push_with::<BadgeIcon, _>(move |icon, ctx| {
                icon.configure(ctx, ICON, edge)?;
                icon.automation_id(id);
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn append_decoration(parent: &DynChildrenHandle, theme: &Theme) -> anyhow::Result<()> {
    let theme = theme.clone();
    parent.push_with::<BadgeRender, _>(move |badge, ctx| {
        badge.configure(
            ctx,
            &theme,
            BadgeRenderProps {
                variant: BadgeVariant::Link,
                ..Default::default()
            },
        )?;
        badge
            .root
            .width(px(365.0))
            .justify_content(justify_flex_start());
        badge.automation_id("decoration");
        let children = badge.root.handle();
        for (id, content) in [
            ("decoration-direct", "Direct"),
            ("decoration-nested", "Nested"),
            ("decoration-blockified", "Blockified"),
            ("decoration-atomic", "Atomic"),
            ("decoration-absolute", "Absolute"),
        ] {
            if matches!(id, "decoration-nested" | "decoration-atomic") {
                children
                    .push_with::<DynChildren, _>(move |wrapper, _| {
                        wrapper
                            .handle()
                            .push_with::<Text, _>(move |text, ctx| {
                                text.text(content.to_owned()).automation_id(id);
                                if id == "decoration-atomic" {
                                    ctx.set_text_decoration_boundary(text.id(), true)?;
                                } else {
                                    text.color(Brush::Solid(Color::rgb(202, 54, 88)))
                                        .underline(None);
                                }
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            } else {
                children
                    .push_with::<Text, _>(move |text, _| {
                        text.text(content.to_owned()).automation_id(id);
                        if id == "decoration-absolute" {
                            text.position(absolute())
                                .inset_left(px(240.0))
                                .inset_top(px(2.0));
                        }
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
        }
        Ok(())
    })?;
    Ok(())
}

fn append_literals(parent: &DynChildrenHandle, theme: &Theme) -> anyhow::Result<()> {
    for case in literal_cases() {
        let theme = theme.clone();
        let label_id = format!("{}-label", case.id);
        let icon_id = format!("{}-icon", case.id);
        if case.composed {
            parent.push_with::<BadgeRender, _>(move |badge, ctx| {
                badge.configure(ctx, &theme, BadgeRenderProps::default())?;
                badge.automation_id(case.id);
                let children = badge.root.handle();
                if case.icon {
                    children
                        .push_with::<BadgeIcon, _>(move |icon, ctx| {
                            icon.configure(ctx, ICON, BadgeIconEdge::Start)?;
                            icon.automation_id(icon_id);
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                children
                    .push_with::<TextNode, _>(move |label, _| {
                        label.automation_id(label_id);
                        label.set_text(case.label)
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })?;
        } else {
            parent.push_with::<Badge, _>(move |badge, _| {
                badge.configure(
                    &theme,
                    BadgeProps {
                        label: &case.label,
                        icon: case.icon.then_some(ICON),
                        ..Default::default()
                    },
                )?;
                badge.automation_id(case.id);
                badge.label.automation_id(label_id);
                badge.icon.automation_id(icon_id);
                Ok(())
            })?;
        }
    }
    Ok(())
}

pub fn populate(
    root: &mut DynChildren,
    ctx: &mut BuildContext,
    theme: &Theme,
    state: &SceneState,
) -> anyhow::Result<()> {
    root.width(px(860.0))
        .height(px(360.0))
        .pad(px(24.0))
        .flex_direction(flex_column())
        .gap(px(22.0))
        .automation_id("badge-scene")
        .semantic_value(&state.activations);
    root.surface_mut().color(theme.tokens.get_val().background);
    theme.provide_text_style(ctx, root.id())?;
    for anchor in [false, true] {
        let theme = theme.clone();
        let state = state.clone();
        row(&root.handle(), move |row, _| {
            const SPAN: [&str; 6] = [
                "span-default",
                "span-secondary",
                "span-destructive",
                "span-outline",
                "span-ghost",
                "span-link",
            ];
            const LINK: [&str; 6] = [
                "link-default",
                "link-secondary",
                "link-destructive",
                "link-outline",
                "link-ghost",
                "link-link",
            ];
            for ((label, variant), id) in VARIANTS.into_iter().zip(if anchor { LINK } else { SPAN })
            {
                append(
                    row,
                    &theme,
                    &state,
                    Sample {
                        id,
                        label,
                        variant,
                        host: if anchor { Host::Anchor } else { Host::Span },
                        ..Default::default()
                    },
                )?;
            }
            Ok(())
        })?;
    }

    let colors = theme.clone();
    let shared = state.clone();
    row(&root.handle(), move |row, _| {
        use BadgeIconEdge::*;
        for (id, icons) in [
            ("plain", [].as_slice()),
            ("unmarked", [("unmarked-icon", Unmarked)].as_slice()),
            ("leading", [("leading-icon", Start)].as_slice()),
            ("trailing", [("trailing-icon", End)].as_slice()),
            (
                "both",
                [("both-start", Start), ("both-end", End)].as_slice(),
            ),
            ("rtl", [("rtl-icon", Start)].as_slice()),
        ] {
            append(
                row,
                &colors,
                &shared,
                Sample {
                    id,
                    icons,
                    label: "Verified",
                    rtl: id == "rtl",
                    ..Default::default()
                },
            )?;
        }
        Ok(())
    })?;

    let colors = theme.clone();
    let shared = state.clone();
    row(&root.handle(), move |row, _| {
        append(
            row,
            &colors,
            &shared,
            Sample {
                id: "invalid",
                label: "Invalid",
                variant: BadgeVariant::Destructive,
                host: Host::Invalid,
                ..Default::default()
            },
        )?;
        append(
            row,
            &colors,
            &shared,
            Sample {
                id: "placeholder",
                label: "Placeholder",
                variant: BadgeVariant::Outline,
                host: Host::Placeholder,
                ..Default::default()
            },
        )?;
        let colors_inner = colors.clone();
        let state_inner = shared.clone();
        row.push_with::<DynChildren, _>(move |parent, ctx| {
            ctx.provide_text_style(
                parent.id(),
                TextStyle {
                    color: Some(Brush::Solid(Color::rgb(49, 92, 145))),
                    ..Default::default()
                },
            )?;
            append(
                &parent.handle(),
                &colors_inner,
                &state_inner,
                Sample {
                    id: "inherited",
                    label: "Inherited",
                    variant: BadgeVariant::Ghost,
                    ..Default::default()
                },
            )
        })
        .map_err(anyhow::Error::from)?;
        append(
            row,
            &colors,
            &shared,
            Sample {
                id: "live",
                label: "Live",
                ..Default::default()
            },
        )?;
        append(
            row,
            &colors,
            &shared,
            Sample {
                id: "clipped",
                label: "No wrapping here",
                variant: BadgeVariant::Outline,
                ..Default::default()
            },
        )?;
        Ok(())
    })?;
    let colors = theme.clone();
    let shared = state.clone();
    row(&root.handle(), move |row, _| {
        append(
            row,
            &colors,
            &shared,
            Sample {
                id: "custom",
                label: "Custom button",
                variant: BadgeVariant::Ghost,
                host: Host::Button,
                ..Default::default()
            },
        )?;
        append_decoration(row, &colors).map_err(Into::into)
    })?;
    let colors = theme.clone();
    row(&root.handle(), move |row, _| {
        append_literals(row, &colors).map_err(Into::into)
    })?;
    Ok(())
}
