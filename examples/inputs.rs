//! Real native input and textarea interaction acceptance against the official browser fixture.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Ime, Key, ModifiersState, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
    },
    input::{Input, InputEvents, InputProps, InputState},
    textarea::{Textarea, TextareaEvents, TextareaProps, TextareaState},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
#[path = "inputs/sizing.rs"]
mod sizing;
#[component(hierarchy:root {heading inputs textarea})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    inputs: DynChildren,
    #[child]
    textarea: Textarea,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            theme.style.set(gfx_ui_shadcn::style::Style::Vega);
        }
        self.root
            .flex_grow(1.0)
            .flex_basis(px(0.0))
            .min_width(px(0.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .pad(px(24.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Text inputs".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        self.inputs.flex_direction(flex_column()).gap(px(16.0));
        for (name, label, value, placeholder, readonly, disabled, invalid) in [
            ("empty", "Email", "", "Your email", false, false, false),
            ("readonly", "Read only", "Read only", "", true, false, false),
            ("disabled", "Disabled", "Disabled", "", false, true, false),
            ("invalid", "Invalid", "Invalid", "", false, false, true),
            ("unicode", "Unicode", "e\u{301}👨‍👩‍👧‍👦", "", false, false, false),
        ] {
            let state = InputState::new(value);
            state.read_only.set(readonly);
            state.disabled.set(disabled);
            state.invalid.set(invalid);
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            self.inputs
                .handle()
                .push_with::<Input, _>(move |input, ctx| {
                    input.configure(
                        ctx,
                        &theme,
                        &state,
                        InputProps {
                            accessible_name: label,
                            placeholder,
                        },
                        InputEvents::default(),
                    )?;
                    input.automation_id(format!("{prefix}-input-{name}"));
                    input
                        .root
                        .caret
                        .automation_id(format!("{prefix}-caret-{name}"));
                    input
                        .root
                        .viewport
                        .automation_id(format!("{prefix}-viewport-{name}"));
                    input
                        .root
                        .content
                        .automation_id(format!("{prefix}-content-{name}"));
                    Ok(())
                })?;
        }
        self.textarea.configure(
            ctx,
            &theme,
            &TextareaState::new(""),
            TextareaProps {
                accessible_name: "Message",
                placeholder: if sizing::enabled() {
                    sizing::PLACEHOLDER
                } else {
                    "Your message"
                },
            },
            TextareaEvents::default(),
        )?;
        self.textarea.automation_id(format!("{prefix}-textarea"));
        self.textarea
            .root
            .viewport
            .automation_id(format!("{prefix}-textarea-viewport"));
        self.textarea
            .root
            .content
            .automation_id(format!("{prefix}-textarea-content"));
        self.textarea
            .root
            .caret
            .automation_id(format!("{prefix}-textarea-caret"));
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Inputs {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Inputs {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row())
            .color(gfx_ui::Color::WHITE);
        self.light.configure(ctx, Mode::Light, "light")?;
        self.dark.configure(ctx, Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct InputsApp {
    window: Window<Inputs>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native text inputs".into(),
        width: sizing::window_width(),
        height: 640,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if sizing::enabled() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(1, sizing::scenario());
    } else if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-inputs").step(
                "Native editing, focus, readonly, undo and IME",
                |ui| async move {
                    ui.wait_for_id("light-input-empty").visible().await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-inputs.png")?;
                    let unicode = ui.find_by_id("light-input-unicode").await?;
                    unicode.focus().await?;
                    ui.press_key(Key::Named(NamedKey::End)).await?;
                    ui.press_key(Key::Named(NamedKey::Backspace)).await?;
                    ui.wait_for_id("light-input-unicode")
                        .value("e\u{301}")
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Backspace)).await?;
                    ui.wait_for_id("light-input-unicode").value("e").await?;
                    let field = ui.find_by_id("light-input-empty").await?;
                    field.focus().await?;
                    ui.type_text("a\nb").await?;
                    ui.wait_for_id("light-input-empty").value("a b").await?;
                    ui.set_modifiers(ModifiersState::CONTROL).await?;
                    ui.press_key(Key::Character("z".to_owned())).await?;
                    ui.set_modifiers(ModifiersState::empty()).await?;
                    ui.wait_for_id("light-input-empty").value("").await?;
                    ui.ime(Ime::Preedit("ni".to_owned(), Some((2, 2)))).await?;
                    ui.ime(Ime::Commit("你".to_owned())).await?;
                    ui.wait_for_id("light-input-empty").value("你").await?;
                    let long = "abcdefghijklmnopqrstuvwxyz0123456789".repeat(6);
                    field.set_value(long.clone()).await?;
                    ui.press_key(Key::Named(NamedKey::End)).await?;
                    ui.wait_for_id("light-input-empty").value(long).await?;
                    let caret = ui
                        .find_by_id("light-caret-empty")
                        .await?
                        .snapshot()
                        .await?
                        .bounds;
                    let viewport = ui
                        .find_by_id("light-viewport-empty")
                        .await?
                        .snapshot()
                        .await?
                        .bounds;
                    assert!(
                        caret.x >= viewport.x - 1.0
                            && caret.x + caret.width <= viewport.x + viewport.width + 1.0,
                        "long text caret escaped its viewport: {caret:?} {viewport:?}"
                    );
                    assert!(
                        caret.x >= viewport.x + viewport.width - 3.0,
                        "End did not move caret to the visible right edge: {caret:?} {viewport:?}"
                    );
                    ui.press_key(Key::Named(NamedKey::Home)).await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-inputs-scroll.png")?;
                    ui.find_by_id("light-input-readonly").await?.focus().await?;
                    ui.type_text("unchanged").await?;
                    ui.wait_for_id("light-input-readonly")
                        .value("Read only")
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-input-invalid").focused(true).await?;
                    ui.find_by_id("light-textarea").await?.focus().await?;
                    ui.type_text("one").await?;
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    ui.type_text("two").await?;
                    ui.wait_for_id("light-textarea").value("one\ntwo").await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-inputs-editing.png")?;
                    let textarea = ui.find_by_id("light-textarea").await?;
                    let before = textarea.snapshot().await?.bounds;
                    let from = (
                        before.x + before.width - 5.0,
                        before.y + before.height - 5.0,
                    );
                    ui.drag(from, (from.0, from.1 + 40.0), 12).await?;
                    let after = textarea.snapshot().await?.bounds;
                    assert!(
                        (after.height - before.height - 40.0).abs() <= 1.0,
                        "textarea resize did not follow pointer: {before:?} {after:?}"
                    );
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(InputsApp { window }).run(())
}
