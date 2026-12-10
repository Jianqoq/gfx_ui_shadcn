#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    data::{Attributes, DataAttributes},
    field::{
        ControlKind, DescriptionPosition, Field, FieldContent, FieldContext, FieldDescription,
        FieldError, FieldErrorState, FieldGroup, FieldGroupContext, FieldLabel, FieldLabelProps,
        FieldProps, FieldSet, FieldState, FieldTextProps, GroupKind, LegendVariant, Orientation,
    },
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, settled_semantic_snapshot},
        var::State,
    },
    input::{Input, InputEvents, InputProps},
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {label input description error})]
struct Email {
    #[child]
    root: Field,
    #[child]
    label: FieldLabel,
    #[child]
    input: Input,
    #[child]
    description: FieldDescription,
    #[child]
    error: FieldError,
}
impl Email {
    fn configure(
        &mut self,
        ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext,
        theme: &Theme,
    ) -> anyhow::Result<()> {
        let state = FieldState::default();
        state.invalid.set(true);
        self.root.configure(theme, &state, FieldProps::default());
        let scope = self.root.context().clone();
        let value = scope.text_state("");
        self.input.configure(
            ctx,
            theme,
            &value,
            InputProps {
                accessible_name: "Email",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.root.style_text_control(&mut self.input.root);
        self.label.configure(
            ctx,
            theme,
            &scope,
            FieldLabelProps {
                text: "Email",
                target: Some(self.input.id()),
                ..Default::default()
            },
        )?;
        self.label
            .link()
            .connect_text_input(ctx, &mut *self.input)?;
        self.description
            .configure(theme, "Account updates", DescriptionPosition::default());
        self.error.configure(
            ctx,
            theme,
            &FieldErrorState::new(vec![Some("Invalid email".into())]),
        )?;
        self.input
            .semantic_described_by([self.description.id()])
            .semantic_error_message(self.error.id());
        Ok(())
    }
}
#[test]
fn field_parts_compose_directly_in_an_external_native_hierarchy_with_browser_geometry() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut email = Email::build(ctx).unwrap();
        email.configure(ctx, &theme).unwrap();
        let s = semantic_snapshot(&mut *email, ctx, (400.0, 300.0)).unwrap();
        assert_eq!(email.root.root.get_size().1, 112.25);
        assert_eq!(email.label.root.get_size().1, 19.25);
        assert_eq!(email.description.root.get_size().1, 21.0);
        let label = email.label.get_base().world_bounds();
        let input = email.input.get_base().world_bounds();
        assert_eq!(input.y0, label.y1 + 8.0);
        assert_eq!(
            email.description.get_base().world_bounds().y0,
            input.y1 + 4.0
        );
        let input = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::TextField)
            .unwrap();
        let label = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Label && n.name.as_deref() == Some("Email"))
            .unwrap();
        assert_eq!(input.labelled_by, [label.id]);
        assert_eq!(input.invalid, Some(true));
    });
}

#[component(hierarchy:field {preceding description error trailing})]
struct DescriptionSpacing {
    #[child]
    field: Field,
    #[child]
    preceding: DataAttributes<Rect>,
    #[child]
    description: FieldDescription,
    #[child]
    error: FieldError,
    #[child]
    trailing: FieldError,
}

#[test]
fn field_description_source_spacing_matches_committed_browser_siblings() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/field-slots-browser.json")).unwrap();
    let phases = report["descriptionSpacing"].as_array().unwrap();
    assert_eq!(phases.len(), 12);
    for (style_name, style, base_gap) in [("nova", Style::Nova, 8.0), ("vega", Style::Vega, 12.0)] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            let mut scene = DescriptionSpacing::build(ctx).unwrap();
            scene
                .field
                .configure(&theme, &FieldState::default(), FieldProps::default());
            scene.preceding.height(px(12.0));
            let metadata = State::new(Attributes::default());
            scene.preceding.configure(ctx, &metadata).unwrap();
            scene.description.configure(
                &theme,
                "Use a work email.",
                DescriptionPosition::default(),
            );
            let feedback = FieldErrorState::default();
            let hidden = FieldErrorState::default();
            scene.error.configure(ctx, &theme, &feedback).unwrap();
            scene.trailing.configure(ctx, &theme, &hidden).unwrap();
            // Like display:none, a painted-out element still participates while rendered.
            scene.trailing.visible(false);

            let mut fieldset = FieldSet::build(ctx).unwrap();
            fieldset.configure(&theme, None, GroupKind::Default);
            fieldset.legend.automation_id("fieldset-legend");
            let caption_theme = theme.clone();
            fieldset
                .content
                .handle()
                .push_with::<FieldDescription, _>(move |description, _| {
                    description.configure(
                        &caption_theme,
                        "Choose your profile settings.",
                        DescriptionPosition::default(),
                    );
                    description.automation_id("fieldset-help");
                    Ok(())
                })
                .unwrap();

            let description_id = scene.description.id();
            let gap = |scene: &DescriptionSpacing| {
                let previous = scene.preceding.get_base().world_bounds();
                let description = scene.description.get_base().world_bounds();
                description.y0 - previous.y1
            };
            let errors = |show| {
                if show {
                    vec![Some("Required".to_owned())]
                } else {
                    vec![]
                }
            };
            for phase in phases.iter().filter(|phase| phase["style"] == style_name) {
                metadata.set(if phase["legend"] == true {
                    Attributes::default().with("variant", "legend")
                } else {
                    Attributes::default()
                });
                feedback.errors.set(errors(phase["error"] == true));
                hidden.errors.set(errors(phase["trailing"] == true));
                settled_semantic_snapshot(&mut *scene, ctx, (320.0, 200.0)).unwrap();
                let expected = phase["gap"].as_f64().unwrap();
                assert!(
                    (gap(&scene) - expected).abs() < 0.03,
                    "{style_name}/{}: native gap {}, browser {expected}",
                    phase["step"],
                    gap(&scene)
                );
                assert_eq!(scene.description.id(), description_id);

                let variant = if phase["legend"] == true {
                    LegendVariant::Legend
                } else {
                    LegendVariant::Label
                };
                fieldset.legend.configure(&theme, "Profile", variant);
                let snapshot =
                    settled_semantic_snapshot(&mut *fieldset, ctx, (320.0, 200.0)).unwrap();
                let legend = snapshot
                    .unique_node_by_automation_id("fieldset-legend")
                    .unwrap()
                    .bounds;
                let help = snapshot
                    .unique_node_by_automation_id("fieldset-help")
                    .unwrap()
                    .bounds;
                let expected = phase["fieldsetGap"].as_f64().unwrap();
                let actual = f64::from(help.y - legend.y - legend.height);
                assert!(
                    (actual - expected).abs() < 0.03,
                    "{style_name}/{}: native legend gap {actual}, browser {expected}",
                    phase["step"],
                );
            }

            scene.description.margin_top(px(7.0));
            feedback.errors.set(errors(true));
            settled_semantic_snapshot(&mut *scene, ctx, (320.0, 200.0)).unwrap();
            assert_eq!(gap(&scene), base_gap + 7.0);
            scene
                .description
                .configure(&theme, "Use a work email.", DescriptionPosition::Normal);
            settled_semantic_snapshot(&mut *scene, ctx, (320.0, 200.0)).unwrap();
            assert_eq!(gap(&scene), base_gap);
        });
    }
}

#[component(hierarchy:root {label input})]
struct Responsive {
    #[child]
    root: Field,
    #[child]
    label: FieldLabel,
    #[child]
    input: Input,
}
#[test]
fn responsive_fields_use_the_container_breakpoint_and_preserve_node_identity() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let group = FieldGroupContext::default();
        let mut field = Responsive::build(ctx).unwrap();
        field.root.configure(
            &theme,
            &FieldState::default(),
            FieldProps {
                orientation: Orientation::Responsive,
                group: Some(&group),
                ..Default::default()
            },
        );
        let scope = field.root.context().clone();
        field
            .input
            .configure(
                ctx,
                &theme,
                &scope.text_state("UTC"),
                InputProps {
                    accessible_name: "Timezone",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        field.root.style_text_control(&mut field.input.root);
        field.input.width(px(100.0));
        field
            .label
            .configure(
                ctx,
                &theme,
                &scope,
                FieldLabelProps {
                    text: "Timezone",
                    target: Some(field.input.id()),
                    ..Default::default()
                },
            )
            .unwrap();
        let ids = (field.id(), field.label.id(), field.input.id());
        for (width, horizontal) in [
            (0.0, false),
            (447.0, false),
            (447.99, false),
            (448.0, true),
            (600.0, true),
            (320.0, false),
        ] {
            group.inline_size.set(width);
            semantic_snapshot(&mut *field, ctx, (400.0, 200.0)).unwrap();
            assert_eq!(field.root.context().horizontal.get_val(), horizontal);
            assert_eq!(
                field.root.root.get_size().1,
                if horizontal { 32.0 } else { 59.25 }
            );
            assert_eq!((field.id(), field.label.id(), field.input.id()), ids);
        }
        group.inline_size.set(600.0);
        theme.style.set(Style::Vega);
        semantic_snapshot(&mut *field, ctx, (400.0, 200.0)).unwrap();
        assert_eq!(field.root.root.get_size().1, 36.0);
    });
}
#[component(hierarchy:root {a b})]
struct Group {
    #[child]
    root: FieldGroup,
    #[child]
    a: Rect,
    #[child]
    b: Rect,
}
#[component(hierarchy:root {a b})]
struct Content {
    #[child]
    root: FieldContent,
    #[child]
    a: Rect,
    #[child]
    b: Rect,
}
#[test]
fn group_and_content_spacing_follow_styles_and_reconfiguration_without_remounting() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = Group::build(ctx).unwrap();
        group.a.height(px(10.0));
        group.b.height(px(10.0));
        group
            .root
            .configure(ctx, &theme, GroupKind::Default, false)
            .unwrap();
        for (style, height) in [(Style::Nova, 40.0), (Style::Vega, 48.0)] {
            theme.style.set(style);
            semantic_snapshot(&mut *group, ctx, (400.0, 200.0)).unwrap();
            assert_eq!(group.root.root.get_size().1, height);
        }
        group
            .root
            .configure(ctx, &theme, GroupKind::Default, true)
            .unwrap();
        semantic_snapshot(&mut *group, ctx, (400.0, 200.0)).unwrap();
        assert_eq!(group.root.root.get_size().1, 36.0);
        group
            .root
            .configure(ctx, &theme, GroupKind::Checkbox, false)
            .unwrap();
        semantic_snapshot(&mut *group, ctx, (400.0, 200.0)).unwrap();
        assert_eq!(group.root.root.get_size().1, 32.0);
        let mut content = Content::build(ctx).unwrap();
        content.a.height(px(10.0));
        content.b.height(px(10.0));
        content.root.configure(&theme);
        for (style, height) in [(Style::Nova, 22.0), (Style::Vega, 24.0)] {
            theme.style.set(style);
            semantic_snapshot(&mut *content, ctx, (400.0, 200.0)).unwrap();
            assert_eq!(content.root.root.get_size().1, height);
        }
    });
}
#[test]
fn fieldset_native_disability_spares_the_first_legend() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let disabled = gfx_ui_shadcn::gfx_ui::var::StateCell::new(false);
        let mut set = FieldSet::build(ctx).unwrap();
        set.configure(&theme, Some(&disabled), GroupKind::Default);
        set.legend.configure(
            &theme,
            FieldTextProps {
                text: "Profile",
                custom: true,
            },
            LegendVariant::Legend,
        );
        set.legend
            .content
            .handle()
            .push_with::<gfx_ui_shadcn::button::Button, _>(|button, ctx| {
                button.configure(
                    ctx,
                    &Theme::default(),
                    gfx_ui_shadcn::button::ButtonProps {
                        label: "Legend action",
                        ..Default::default()
                    },
                    Default::default(),
                )?;
                Ok(())
            })
            .unwrap();
        set.content
            .handle()
            .push_with::<Input, _>(|input, ctx| {
                input.configure(
                    ctx,
                    &Theme::default(),
                    &gfx_ui_shadcn::input::InputState::new(""),
                    InputProps {
                        accessible_name: "Body input",
                        ..Default::default()
                    },
                    InputEvents::default(),
                )?;
                Ok(())
            })
            .unwrap();
        for off in [false, true, false] {
            disabled.set(off);
            let s = semantic_snapshot(&mut *set, ctx, (400.0, 200.0)).unwrap();
            let input = s
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Body input"))
                .unwrap();
            let legend = s
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Legend action"))
                .unwrap();
            assert_eq!(input.disabled, off);
            assert_eq!(input.focusable, !off);
            assert!(!legend.disabled);
            assert!(legend.focusable);
            let group = s
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Group)
                .unwrap();
            assert_eq!(group.labelled_by.len(), 1);
        }
    });
}
#[test]
fn field_context_combines_its_own_and_fieldset_disability_and_retires_previous_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let first = FieldState::default();
        let second = FieldState::default();
        let parent = gfx_ui_shadcn::field::FieldSetContext::default();
        let mut field = Field::build(ctx).unwrap();
        field.configure(
            &theme,
            &first,
            FieldProps {
                fieldset: Some(&parent),
                ..Default::default()
            },
        );
        field.configure(
            &theme,
            &second,
            FieldProps {
                fieldset: Some(&parent),
                ..Default::default()
            },
        );
        first.disabled.set(true);
        first.invalid.set(true);
        assert!(!field.context().disabled.get_val());
        assert!(!field.context().invalid.get_val());
        parent.disabled.set(true);
        assert!(field.context().disabled.get_val());
        parent.disabled.set(false);
        second.disabled.set(true);
        assert!(field.context().disabled.get_val());
        second.disabled.set(false);
        assert!(!field.context().disabled.get_val());
        second.invalid.set(true);
        assert!(field.context().invalid.get_val());
        let scope = field.context().clone();
        let input = scope.text_state("A");
        let checkbox = scope.checkable_state(false);
        assert!(input.invalid.get_val() && checkbox.invalid.get_val());
    });
}
#[test]
fn invalid_label_replacement_does_not_retire_the_existing_name_and_configuration() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut label = FieldLabel::build(ctx).unwrap();
        let field = FieldContext::default();
        label
            .configure(
                ctx,
                &theme,
                &field,
                FieldLabelProps {
                    text: "Keep",
                    ..Default::default()
                },
            )
            .unwrap();
        let id = label.id();
        assert!(
            label
                .configure(
                    ctx,
                    &theme,
                    &field,
                    FieldLabelProps {
                        text: "Lost",
                        target: Some(id),
                        ..Default::default()
                    }
                )
                .is_err()
        );
        let s = semantic_snapshot(&mut *label, ctx, (200.0, 80.0)).unwrap();
        assert!(s.nodes.iter().any(|n| n.name.as_deref() == Some("Keep")));
    });
}

#[test]
fn field_title_uses_the_installed_font_size_line_height_after_class_merge() {
    use gfx_ui_shadcn::field::FieldTitle;
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut title = FieldTitle::build(ctx).unwrap();
        title.configure(&theme, "Security alerts", &FieldContext::default());
        let id = title.id();
        for style in [Style::Nova, Style::Vega] {
            theme.style.set(style);
            semantic_snapshot(title.as_mut(), ctx, (300.0, 100.0)).unwrap();
            assert_eq!(
                title.get_base().get_size().1,
                20.0,
                "installed text-sm removes the earlier leading-snug; FieldTitle uses 20px independently of FieldLabel's 19.25px"
            );
            assert_eq!(title.id(), id);
        }
    });
}

#[test]
fn absolute_field_separator_keeps_the_official_one_pixel_rule() {
    with_build_context(|ctx| {
        for style in [Style::Nova, Style::Vega] {
            let theme = Theme::default();
            theme.style.set(style);
            let mut separator = gfx_ui_shadcn::field::FieldSeparator::build(ctx).unwrap();
            separator.configure(&theme, "Or continue with", false);
            let snapshot = semantic_snapshot(separator.as_mut(), ctx, (300.0, 100.0)).unwrap();
            assert_eq!(separator.rule.root.get_size(), (300.0, 1.0));
            assert_eq!(
                separator.rule.root.get_taffy_pos().1 - separator.root.get_taffy_pos().1,
                10.0
            );
            let rule = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Separator)
                .unwrap();
            assert_eq!(rule.bounds.height, 1.0);
        }
    });
}

#[component(hierarchy:group { field { default_child explicit_child wrapper { nested } } other })]
struct AutomaticWidths {
    #[child]
    group: FieldGroup,
    #[child]
    field: Field,
    #[child]
    default_child: Rect,
    #[child]
    explicit_child: Rect,
    #[child]
    wrapper: Rect,
    #[child]
    nested: Rect,
    #[child]
    other: Rect,
}

#[component(hierarchy:field {control tall content wrapper})]
struct ContentAlignment {
    #[child]
    field: Field,
    #[child]
    control: Rect,
    #[child]
    tall: Rect,
    #[child]
    content: FieldContent,
    #[child]
    wrapper: Rect,
}

#[test]
fn horizontal_field_aligns_from_committed_direct_content_and_preserves_authored_hint() {
    use gfx_ui_shadcn::gfx_ui::testing::settled_semantic_snapshot;

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = ContentAlignment::build(ctx).unwrap();
        let state = FieldState::default();
        let horizontal = FieldProps {
            orientation: Orientation::Horizontal,
            ..Default::default()
        };
        scene.field.configure(&theme, &state, horizontal);
        scene
            .field
            .style_control(scene.control.as_mut(), ControlKind::Checkbox);
        scene.control.height(px(16.0));
        scene.tall.width(px(24.0)).height(px(40.0));
        scene.content.configure(&theme);
        scene.content.height(px(36.0));
        scene.wrapper.width(px(24.0)).height(px(0.0));

        let field = scene.field.id();
        let control = scene.control.id();
        let tall = scene.tall.id();
        let content = scene.content.id();
        let wrapper = scene.wrapper.id();
        let offset = |scene: &ContentAlignment| {
            scene.control.get_base().world_bounds().y0 - scene.field.get_base().world_bounds().y0
        };
        settled_semantic_snapshot(scene.as_mut(), ctx, (360.0, 200.0)).unwrap();
        assert!(scene.field.context().has_content.get_val());
        assert_eq!(offset(&scene), 1.0);

        ctx.tree.set_children(wrapper, &[content]).unwrap();
        ctx.tree
            .set_children(field, &[control, tall, wrapper])
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (360.0, 200.0)).unwrap();
        assert!(!scene.field.context().has_content.get_val());
        assert_eq!(offset(&scene), 12.0);

        scene.field.configure(
            &theme,
            &state,
            FieldProps {
                has_content: true,
                ..horizontal
            },
        );
        scene
            .field
            .style_control(scene.control.as_mut(), ControlKind::Checkbox);
        settled_semantic_snapshot(scene.as_mut(), ctx, (360.0, 200.0)).unwrap();
        assert!(scene.field.context().has_content.get_val());
        assert_eq!(offset(&scene), 1.0);

        scene.field.configure(&theme, &state, horizontal);
        scene
            .field
            .style_control(scene.control.as_mut(), ControlKind::Checkbox);
        ctx.tree.set_children(wrapper, &[]).unwrap();
        ctx.tree
            .set_children(field, &[control, tall, content, wrapper])
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (360.0, 200.0)).unwrap();
        assert!(scene.field.context().has_content.get_val());
        assert_eq!(offset(&scene), 1.0);
    });
}

#[test]
fn field_width_projection_preserves_inline_children_and_restores_reparented_defaults() {
    use gfx_ui_shadcn::gfx_ui::{
        lib::taffy::Dimension, testing::settled_semantic_snapshot, var::StateCell,
    };

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = AutomaticWidths::build(ctx).unwrap();
        let group_width = StateCell::new(Dimension::length(451.));
        let measured = FieldGroupContext::default();
        scene
            .group
            .configure(ctx, &theme, GroupKind::Default, false)
            .unwrap();
        scene.group.width(&group_width).pad_left(px(4.));
        scene.field.configure(
            &theme,
            &FieldState::default(),
            FieldProps {
                orientation: Orientation::Responsive,
                group: Some(&measured),
                ..Default::default()
            },
        );
        scene.default_child.default_width(px(16.)).height(px(20.));
        scene
            .explicit_child
            .width(px(42.))
            .default_width(px(16.))
            .height(px(20.));
        scene.wrapper.default_width(px(18.)).height(px(20.));
        scene.nested.default_width(px(12.)).height(px(10.));
        let (field, natural, explicit, wrapper, nested, other) = (
            scene.field.id(),
            scene.default_child.id(),
            scene.explicit_child.id(),
            scene.wrapper.id(),
            scene.nested.id(),
            scene.other.id(),
        );
        let current_width = |ctx: &gfx_ui_shadcn::gfx_ui::build::BuildContext, id| {
            ctx.tree.taffy_style(id).unwrap().size.width
        };

        for (outer_width, row, child_rule) in [
            (451., false, Dimension::percent(1.)),
            (452., true, Dimension::auto()),
            (450., false, Dimension::percent(1.)),
        ] {
            group_width.set(Dimension::length(outer_width));
            // Headless layout does not dispatch native layout-watch callbacks. The
            // DX12 fixture exercises automatic group discovery and measurement.
            measured.inline_size.set(outer_width - 4.);
            settled_semantic_snapshot(scene.as_mut(), ctx, (560., 300.)).unwrap();
            assert_eq!(scene.field.context().horizontal.get_val(), row);
            assert_eq!(current_width(ctx, natural), child_rule);
            assert_eq!(current_width(ctx, explicit), Dimension::length(42.));
            assert_eq!(current_width(ctx, wrapper), child_rule);
            assert_eq!(current_width(ctx, nested), Dimension::length(12.));
            assert_eq!(
                ctx.tree.taffy_style(natural).unwrap().size.height,
                Dimension::length(20.),
            );
        }

        // Reparenting cannot retain the previous Field owner's preferred width.
        ctx.tree.set_children(other, &[natural]).unwrap();
        ctx.tree.set_children(field, &[explicit, wrapper]).unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (560., 300.)).unwrap();
        assert_eq!(current_width(ctx, natural), Dimension::length(16.));
        assert_eq!(current_width(ctx, explicit), Dimension::length(42.));
    });
}
