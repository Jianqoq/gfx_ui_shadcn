//! Standalone native window for Windows UI Automation Switch verification.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::CheckableState,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::State,
    },
    label::{Label, LabelProps},
    style::Style,
    switch::{Switch, SwitchProps, SwitchRenderProps},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {
    direct sibling_label sibling wrapped_label { wrapped } implicit_label { implicit } read_only disabled update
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
    wrapped_label: Label,
    #[child]
    wrapped: Switch,
    #[child]
    implicit_label: Label,
    #[child]
    implicit: Switch,
    #[child]
    read_only: Switch,
    #[child]
    disabled: Switch,
    #[child]
    update: Button,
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
        let read_only = CheckableState::new(true);
        read_only.read_only.set(true);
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
                CheckableState::default(),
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
                &mut self.read_only,
                read_only,
                "read-only",
                "Send receipts",
                false,
                144.,
            ),
            (
                &mut self.disabled,
                disabled,
                "disabled",
                "Delivery tracking",
                true,
                176.,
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
        for (label, switch, text, target, implicit, y) in [
            (
                &mut self.sibling_label,
                &mut self.sibling,
                "Auto sync",
                Some(sibling_id),
                false,
                48.,
            ),
            (
                &mut self.wrapped_label,
                &mut self.wrapped,
                "Data archive",
                Some(wrapped_id),
                false,
                80.,
            ),
            (
                &mut self.implicit_label,
                &mut self.implicit,
                "Local storage",
                None,
                true,
                112.,
            ),
        ] {
            label.configure(
                ctx,
                &theme,
                LabelProps {
                    text,
                    target,
                    has_custom_content: implicit,
                    ..Default::default()
                },
            )?;
            position(label.as_mut(), 16., y);
            label.width(px(250.)).height(px(24.));
            label.link().connect(ctx, switch.as_mut())?;
        }
        let sibling_name = State::new("Sync controls".to_owned());
        self.sibling.accessible_name(&sibling_name);
        let archive = State::new("Data archive".to_owned());
        self.wrapped_label.root.accessible_name(&archive);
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
                sibling_name.set(String::new());
                direct.disabled.set(true);
                Ok(())
            }),
        )?;
        position(self.update.as_mut(), 16., 208.);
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
        width: 290,
        height: 260,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    AppRunner::new(Demo { window }).run(())
}
