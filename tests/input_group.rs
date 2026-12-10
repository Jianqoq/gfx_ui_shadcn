//! Shared editor and actual composable group anatomy; browser/native acceptance is separate.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        build::Widget,
        elements::Text,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        testing::{semantic_snapshot, settled_semantic_snapshot},
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupAlign,
        InputGroupInput, InputGroupText, InputGroupTextarea,
    },
    style::Style,
    textarea::{TextareaEvents, TextareaProps, TextareaState},
    theme::{Mode, Theme},
};
#[component(hierarchy:root {group {input addon {copy {label}}} multiline {textarea} plain})]
struct Scene {
    #[child]
    root: Form,
    #[child]
    group: InputGroup,
    #[child]
    input: InputGroupInput,
    #[child]
    addon: InputGroupAddon,
    #[child]
    copy: InputGroupText,
    #[child]
    label: Text,
    #[child]
    multiline: InputGroup,
    #[child]
    textarea: InputGroupTextarea,
    #[child]
    plain: Input,
}
#[test]
fn grouped_controls_share_native_input_semantics_and_reactive_values_without_extra_roots() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            theme.motion.set(MotionPolicy::Instant);
            let mut scene = Scene::build(ctx).unwrap();
            scene
                .root
                .width(px(760.))
                .height(px(540.))
                .flex_direction(flex_column())
                .align_items(align_start())
                .gap(px(16.));
            scene.group.configure(ctx, &theme).unwrap();
            scene.group.width(px(320.)).automation_id("group");
            scene.multiline.configure(ctx, &theme).unwrap();
            scene.multiline.width(px(320.));
            let state = InputState::new("Cash");
            scene
                .input
                .configure(
                    ctx,
                    &theme,
                    &state,
                    InputProps {
                        accessible_name: "Amount",
                        ..Default::default()
                    },
                    InputEvents::default(),
                )
                .unwrap();
            scene.input.automation_id("amount");
            scene
                .addon
                .configure(
                    ctx,
                    &theme,
                    InputGroupAddonProps {
                        align: InputGroupAlign::InlineEnd,
                        ..Default::default()
                    },
                    InputGroupAddonEvents::default(),
                )
                .unwrap();
            scene.copy.configure(ctx, &theme).unwrap();
            scene.label.text("USD".to_owned());
            let multi = TextareaState::new("line 1\nline 2");
            scene
                .textarea
                .configure(
                    ctx,
                    &theme,
                    &multi,
                    TextareaProps {
                        accessible_name: "Memo",
                        ..Default::default()
                    },
                    TextareaEvents::default(),
                )
                .unwrap();
            scene.textarea.automation_id("memo");
            scene
                .plain
                .configure(
                    ctx,
                    &theme,
                    &InputState::default(),
                    InputProps {
                        accessible_name: "Plain",
                        ..Default::default()
                    },
                    InputEvents::default(),
                )
                .unwrap();
            scene
                .root
                .configure(ctx, FormProps::default(), FormEvents::default())
                .unwrap();
            let form = scene.root.context();
            form.bind(
                ctx,
                scene.input.as_ref(),
                FieldProps {
                    name: Some("amount"),
                },
            )
            .unwrap();
            form.bind(
                ctx,
                scene.textarea.as_ref(),
                FieldProps { name: Some("memo") },
            )
            .unwrap();
            let snap = semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
            assert_eq!(scene.input.id(), scene.input.root.root.id());
            assert_eq!(scene.group.id(), scene.group.root.surface().id());
            assert_eq!(
                ctx.tree.children(scene.group.id()).unwrap(),
                vec![scene.input.id(), scene.addon.id()]
            );
            let input = snap.unique_node_by_automation_id("amount").unwrap();
            assert_eq!(input.name.as_deref(), Some("Amount"));
            assert!(!input.disabled);
            assert_eq!(form.data(ctx).unwrap().get("amount"), Some("Cash"));
            assert_eq!(form.data(ctx).unwrap().get("memo"), Some("line 1\nline 2"));
            state.value.set("Changed".to_owned());
            assert_eq!(form.data(ctx).unwrap().get("amount"), Some("Changed"));
            assert!(!scene.textarea.root.root.resize.is_visible());
            let borders = ctx
                .tree
                .taffy_style(scene.input.root.root.surface.id())
                .unwrap()
                .border;
            assert_eq!(
                borders.left,
                gfx_ui_shadcn::gfx_ui::lib::taffy::LengthPercentage::length(0.)
            );
            let borders = ctx
                .tree
                .taffy_style(scene.plain.root.surface.id())
                .unwrap()
                .border;
            assert_eq!(
                borders.left,
                gfx_ui_shadcn::gfx_ui::lib::taffy::LengthPercentage::length(1.)
            );
        });
    }
}
#[test]
fn addon_alignment_changes_real_placement_and_padding_without_reordering_logical_children() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .root
            .width(px(760.))
            .height(px(540.))
            .flex_direction(flex_column());
        scene.group.configure(ctx, &theme).unwrap();
        scene.group.width(px(320.));
        scene
            .input
            .configure(
                ctx,
                &theme,
                &InputState::default(),
                InputProps {
                    accessible_name: "Input",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        let align = StateCell::new(InputGroupAlign::InlineEnd);
        scene
            .addon
            .configure(
                ctx,
                &theme,
                InputGroupAddonProps {
                    align_source: Some(&align),
                    ..Default::default()
                },
                InputGroupAddonEvents::default(),
            )
            .unwrap();
        scene.copy.configure(ctx, &theme).unwrap();
        scene.label.text("USD".to_owned());
        for (alignment, horizontal, start) in [
            (InputGroupAlign::InlineStart, true, true),
            (InputGroupAlign::BlockStart, false, true),
            (InputGroupAlign::InlineEnd, true, false),
        ] {
            align.set(alignment);
            semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
            assert_eq!(
                ctx.tree.taffy_style(scene.input.id()).unwrap().flex_basis,
                gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::percent(0.0),
                "the actual source flex-1 preserves its percentage basis in every alignment"
            );
            let addon = ctx.tree.layout(scene.addon.id()).unwrap().location;
            let input = ctx.tree.layout(scene.input.id()).unwrap().location;
            let (addon, input) = if horizontal {
                (addon.x, input.x)
            } else {
                (addon.y, input.y)
            };
            assert!(
                if start { addon < input } else { addon > input },
                "the source's first/last placement must be real layout, without changing logical children: addon={addon}, input={input}"
            );
            assert_eq!(
                ctx.tree.children(scene.group.id()).unwrap(),
                [scene.input.id(), scene.addon.id()]
            );
        }
        assert_eq!(
            ctx.tree
                .taffy_style(scene.group.id())
                .unwrap()
                .flex_direction,
            flex_row()
        );
        align.set(InputGroupAlign::BlockEnd);
        semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(
            ctx.tree
                .taffy_style(scene.group.id())
                .unwrap()
                .flex_direction,
            flex_column()
        );
        assert_eq!(
            ctx.tree.children(scene.group.id()).unwrap(),
            vec![scene.input.id(), scene.addon.id()]
        );
        let style = ctx
            .tree
            .taffy_style(scene.input.root.root.surface.id())
            .unwrap();
        assert_eq!(
            style.padding.top,
            gfx_ui_shadcn::gfx_ui::lib::taffy::LengthPercentage::length(12.)
        );
        scene
            .addon
            .configure(
                ctx,
                &theme,
                InputGroupAddonProps::default(),
                InputGroupAddonEvents::default(),
            )
            .unwrap();
        align.set(InputGroupAlign::BlockStart);
        semantic_snapshot(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(
            ctx.tree
                .taffy_style(scene.group.id())
                .unwrap()
                .flex_direction,
            flex_row(),
            "the previous align source must retire"
        );
    });
}

#[test]
fn reconfiguring_an_addon_preserves_its_callers_runtime_button_handlers() {
    use gfx_ui_shadcn::input_group::{
        InputGroupButton, InputGroupButtonEvents, InputGroupButtonProps,
    };
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut addon = InputGroupAddon::build(ctx).unwrap();
        addon
            .configure(
                ctx,
                &theme,
                InputGroupAddonProps::default(),
                InputGroupAddonEvents::default(),
            )
            .unwrap();
        let child_theme = theme.clone();
        let (id, _) = addon
            .root
            .handle()
            .push_with::<InputGroupButton, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &child_theme,
                    InputGroupButtonProps {
                        label: "Keep",
                        ..Default::default()
                    },
                    InputGroupButtonEvents::default(),
                )?;
                button.automation_id("retained-action");
                Ok(())
            })
            .unwrap();
        // A queued button changes the direct-child margin. Check the first accepted layout
        // so the handler assertions also cover that the stale pre-mount style was never used.
        let before = settled_semantic_snapshot(addon.as_mut(), ctx, (400., 80.)).unwrap();
        assert_eq!(
            ctx.tree.node(addon.id()).unwrap().style().margin.left,
            gfx_ui_shadcn::gfx_ui::lib::taffy::LengthPercentageAuto::length(-4.8)
        );
        let button = before
            .unique_node_by_automation_id("retained-action")
            .unwrap();
        assert!(button.invokable);
        let node = button.id;
        let native = ctx.tree.children(addon.id()).unwrap()[0];
        let handlers = gfx_ui_shadcn::gfx_ui::testing::pointer_handler_counts(ctx, native);
        assert!(handlers.hovered > 0);
        addon
            .configure(
                ctx,
                &theme,
                InputGroupAddonProps {
                    align: InputGroupAlign::BlockEnd,
                    ..Default::default()
                },
                InputGroupAddonEvents::default(),
            )
            .unwrap();
        let after = semantic_snapshot(addon.as_mut(), ctx, (400., 80.)).unwrap();
        let button = after
            .unique_node_by_automation_id("retained-action")
            .unwrap();
        assert_eq!(button.id, node);
        assert!(addon.root.contains(id));
        assert_eq!(
            gfx_ui_shadcn::gfx_ui::testing::pointer_handler_counts(ctx, native),
            handlers,
            "parent reconfiguration must preserve the real retained child callbacks"
        );
        assert!(
            button.invokable,
            "parent reconfiguration must not remove the retained child's activation route"
        );
    });
}
