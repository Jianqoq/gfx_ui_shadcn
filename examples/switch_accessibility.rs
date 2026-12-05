//! Standalone native window for Windows UI Automation Switch verification.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::CheckableState,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        ids::ElementId,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    style::Style,
    switch::{Switch, SwitchProps, SwitchRenderProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {
    direct sibling_label sibling native_extra wrapped_label { wrapped { native_button_content } }
    outer_fallback implicit_label { implicit inline_tail }
    named_label { named } adjacent_early adjacent adjacent_label { hidden_label_detail } ordered_first ordered_second ordered
    read_only disabled update toggle_label_display cycle_label_reference
})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    direct: Switch,
    #[child]
    sibling_label: Label,
    #[child]
    sibling: Switch,
    #[child]
    native_extra: Label,
    #[child]
    wrapped_label: Label,
    #[child]
    wrapped: Switch,
    #[child]
    native_button_content: Text,
    #[child]
    outer_fallback: Label,
    #[child]
    implicit_label: Label,
    #[child]
    implicit: Switch,
    #[child]
    inline_tail: Text,
    #[child]
    named_label: Label,
    #[child]
    named: Switch,
    #[child]
    adjacent_early: Label,
    #[child]
    adjacent_label: Label,
    #[child]
    hidden_label_detail: Text,
    #[child]
    adjacent: Switch,
    #[child]
    ordered_first: Label,
    #[child]
    ordered_second: Label,
    #[child]
    ordered: Switch,
    #[child]
    read_only: Switch,
    #[child]
    disabled: Switch,
    #[child]
    update: Button,
    #[child]
    toggle_label_display: Button,
    #[child]
    cycle_label_reference: Button,
}

fn position(widget: &mut impl StyleExt, x: f32, y: f32) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y));
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::new(Mode::Light, Style::Nova);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;

        let direct = CheckableState::default();
        let sibling = CheckableState::default();
        let read_only = CheckableState::new(true);
        read_only.read_only.set(true);
        read_only.required.set(true);
        let disabled = CheckableState::new(true);
        disabled.disabled.set(true);
        for (switch, state, id, name, native_button, y) in [
            (
                &mut self.direct,
                direct.clone(),
                "direct",
                "Notifications",
                false,
                16.,
            ),
            (
                &mut self.sibling,
                sibling.clone(),
                "sibling",
                "Sync controls",
                true,
                48.,
            ),
            (
                &mut self.wrapped,
                CheckableState::default(),
                "wrapped",
                "",
                true,
                0.,
            ),
            (
                &mut self.implicit,
                CheckableState::default(),
                "implicit",
                "Hidden input fallback",
                false,
                0.,
            ),
            (
                &mut self.named,
                CheckableState::default(),
                "named",
                "Ignored child name",
                false,
                0.,
            ),
            (
                &mut self.adjacent,
                CheckableState::default(),
                "adjacent",
                "Ignored explicit name",
                false,
                176.,
            ),
            (
                &mut self.ordered,
                CheckableState::default(),
                "ordered",
                "Ignored ordered name",
                false,
                208.,
            ),
            (
                &mut self.read_only,
                read_only,
                "read-only",
                "Send receipts",
                false,
                240.,
            ),
            (
                &mut self.disabled,
                disabled,
                "disabled",
                "Delivery tracking",
                true,
                272.,
            ),
        ] {
            switch.configure_render(
                ctx,
                &theme,
                &state,
                SwitchRenderProps {
                    switch: SwitchProps {
                        accessible_name: name,
                        ..Default::default()
                    },
                    native_button,
                    ..Default::default()
                },
                Default::default(),
            )?;
            position(switch.as_mut(), 210., y);
            switch.automation_id(id);
        }

        let sibling_id = self.sibling.id();
        let wrapped_id = self.wrapped.id();
        let adjacent_id = self.adjacent.id();
        for (label, switch, text, name, target, implicit, y) in [
            (
                &mut self.sibling_label,
                &mut self.sibling,
                "Auto sync",
                None,
                Some(sibling_id),
                false,
                48.,
            ),
            (
                &mut self.wrapped_label,
                &mut self.wrapped,
                "Data archive",
                None,
                Some(wrapped_id),
                false,
                80.,
            ),
            (
                &mut self.implicit_label,
                &mut self.implicit,
                "Local storage",
                None,
                None,
                true,
                112.,
            ),
            (
                &mut self.named_label,
                &mut self.named,
                "Visible notification label",
                Some("Notification policy"),
                None,
                true,
                144.,
            ),
            (
                &mut self.adjacent_label,
                &mut self.adjacent,
                "Adjacent label",
                None,
                Some(adjacent_id),
                false,
                176.,
            ),
        ] {
            label.configure(
                ctx,
                &theme,
                LabelProps {
                    text,
                    accessible_name: name,
                    target,
                    has_custom_content: implicit,
                    ..Default::default()
                },
            )?;
            position(label.as_mut(), 16., y);
            label.width(px(250.)).height(px(24.));
            label.link().connect(ctx, switch.as_mut())?;
        }
        let outer_id = self.implicit.id();
        let order_id = self.ordered.id();
        for (label, target, text, x, y) in [
            (&mut self.native_extra, sibling_id, "Backup sync", 248., 48.),
            (
                &mut self.outer_fallback,
                outer_id,
                "Earlier external label",
                248.,
                112.,
            ),
            (
                &mut self.adjacent_early,
                adjacent_id,
                "Earlier alternative",
                248.,
                176.,
            ),
            (
                &mut self.ordered_first,
                order_id,
                "First ordered label",
                16.,
                208.,
            ),
            (
                &mut self.ordered_second,
                order_id,
                "Second ordered label",
                248.,
                208.,
            ),
        ] {
            label.configure(
                ctx,
                &theme,
                LabelProps {
                    text,
                    target: Some(target),
                    ..Default::default()
                },
            )?;
            position(label.as_mut(), x, y);
            label.width(px(158.)).height(px(24.));
        }
        self.native_extra
            .link()
            .connect(ctx, self.sibling.as_mut())?;
        self.outer_fallback
            .link()
            .connect(ctx, self.implicit.as_mut())?;
        self.adjacent_early.automation_id("earlier-adjacent-label");
        self.adjacent_label.automation_id("adjacent-label");
        let label_visible = StateCell::new(true);
        self.adjacent_label.visible(&label_visible);
        self.native_extra.visible(&label_visible);
        self.hidden_label_detail
            .text("Extra detail".to_owned())
            .semantic_role(SemanticRole::Label)
            .accessible_name("Extra detail")
            .visible(false);
        self.toggle_label_display.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle label display",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                label_visible.set(!label_visible.get_val());
                Ok(())
            }),
        )?;
        position(self.toggle_label_display.as_mut(), 190., 304.);
        self.toggle_label_display
            .automation_id("toggle-label-display");
        self.adjacent_early
            .link()
            .connect(ctx, self.adjacent.as_mut())?;
        self.ordered_second
            .link()
            .connect(ctx, self.ordered.as_mut())?;
        self.ordered_first
            .link()
            .connect(ctx, self.ordered.as_mut())?;

        let ordered = self.ordered.semantics_handle();
        let labels = [self.ordered_second.id(), self.ordered_first.id()];
        let reference_phase = State::new("automatic".to_owned());
        self.cycle_label_reference.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Change label reference",
                ..Default::default()
            },
            ButtonEvents::new({
                let phase = reference_phase.clone();
                move |_| {
                    let next = match phase.get_ref().as_str() {
                        "automatic" => {
                            ordered.set_labelled_by(labels);
                            "explicit"
                        }
                        "explicit" => {
                            ordered.set_labelled_by([ElementId::new(u64::MAX)]);
                            "missing"
                        }
                        "missing" => {
                            ordered.set_labelled_by([]);
                            "empty"
                        }
                        _ => {
                            ordered.clear_labelled_by();
                            "automatic"
                        }
                    };
                    phase.set(next.to_owned());
                    Ok(())
                }
            }),
        )?;
        position(self.cycle_label_reference.as_mut(), 16., 343.);
        self.cycle_label_reference
            .automation_id("cycle-label-reference")
            .accessible_name(&reference_phase);

        self.native_button_content
            .text("Cloud".to_owned())
            .semantic_role(SemanticRole::Label)
            .accessible_name("Cloud");
        self.inline_tail
            .text("privacy".to_owned())
            .semantic_role(SemanticRole::Label)
            .accessible_name("privacy");
        position(self.inline_tail.as_mut(), 120., 0.);

        let child_name = State::new("Hidden input fallback".to_owned());
        self.implicit.accessible_name(&child_name);
        let sibling_name = State::new("Sync controls".to_owned());
        self.sibling.accessible_name(&sibling_name);
        let archive = State::new("Data archive".to_owned());
        self.wrapped_label
            .root
            .semantics_handle()
            .set_name_from_content(&archive);
        self.wrapped_label.text.text(&archive);
        self.update.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Update settings",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                archive.set("Saved archive".to_owned());
                child_name.set("Device backup".to_owned());
                sibling_name.set(String::new());
                direct.disabled.set(true);
                sibling.required.set(true);
                Ok(())
            }),
        )?;
        position(self.update.as_mut(), 16., 304.);
        self.update.automation_id("update");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Switch platform accessibility".into(),
        width: 420,
        height: 390,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    AppRunner::new(Demo { window }).run(())
}
