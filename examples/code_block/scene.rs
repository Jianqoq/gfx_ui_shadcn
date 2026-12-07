use super::Case;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    code_block::*,
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        Color, Command,
        build::{BuildContext, Widget},
        elements::{DynChildrenHandle, Rect, Text, TextSelectionHandle},
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    scroll_area::ScrollAreaContext,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc, sync::Mutex};

pub const PLAIN: &str = "$ cargo test --release --locked --workspace --all-features -- --nocapture\n\nrunning 14 tests\nFinished in 1.05s";
const NUMBERED: &str = "fn main() {\n    let title = \"Build\";\n\n    println!(\"{title}\");\n}";
const TERMINAL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m4 17 6-6-6-6"/><path d="M12 19h8"/></svg>"#;
pub static READING: Mutex<Option<Value>> = Mutex::new(None);

#[component(hierarchy:root {direction {block}})]
pub struct Scene {
    #[child]
    pub(super) root: Rect,
    #[child]
    direction: DirectionProvider,
    #[child]
    block: CodeBlock,
}

impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, case: &Case) -> anyhow::Result<()> {
        let theme = case.theme();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let section = matches!(case.kind.as_str(), "sectioned" | "diff" | "rtl");
        let diff = case.kind == "diff";
        let vertical = case.kind == "vertical";
        let direction = if case.kind == "rtl" {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        self.direction
            .configure(ctx, Some(&StateCell::new(direction)))?;
        self.direction
            .root
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(36.))
            .width(px(if diff { 332. } else { 430. }));
        self.block.configure(
            ctx,
            &theme,
            &CodeBlockState::new(CodeBlockOptions {
                size: if diff {
                    CodeBlockSize::Sm
                } else {
                    CodeBlockSize::Default
                },
                variant: if diff {
                    CodeBlockVariant::Destructive
                } else {
                    CodeBlockVariant::Default
                },
                ..Default::default()
            }),
        )?;
        self.block.root.automation_id("code-block");
        let rail = case.rail_capture();
        let (source, copy) = match case.kind.as_str() {
            "plain" if rail => {
                let plain = "one two three four five six seven eight nine ten ".repeat(30);
                (plain.clone().into(), plain)
            }
            "plain" => (PLAIN.into(), PLAIN.into()),
            "vertical" => {
                let plain = (1..=if rail { 80 } else { 14 })
                    .map(|index| format!("event {index:02}  complete"))
                    .collect::<Vec<_>>()
                    .join("\n");
                (plain.clone().into(), plain)
            }
            "diff" => diff_content(),
            "empty" => ("".into(), String::new()),
            _ => (NUMBERED.into(), NUMBERED.into()),
        };
        let copy = State::new(copy);
        let state = CodeBlockContentState::new(
            source,
            CodeBlockContentOptions {
                line_numbers: section,
                wrap: vertical,
                start_line: if section { 98 } else { 1 },
                ..Default::default()
            },
        );
        let host = self.block.root.handle();
        if section {
            let theme = theme.clone();
            let copy = copy.clone();
            let opts = state.options.clone();
            host.push_with::<CodeBlockHeader, _>(move |header, ctx| {
                header.configure(ctx, &theme)?;
                header.root.automation_id("code-header");
                let children = header.root.handle();
                let theme_title = theme.clone();
                children
                    .push_with::<CodeBlockTitle, _>(move |title, ctx| {
                        title.configure(
                            ctx,
                            &theme_title,
                            &State::new(if diff { "history.rs" } else { "build.rs" }.into()),
                            Some(TERMINAL),
                        )?;
                        title.root.automation_id("code-title");
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
                actions(&children, &theme, &copy, diff.then(|| opts.clone()))?;
                Ok(())
            })?;
        }
        if case.kind == "plain" {
            actions(&host, &theme, &copy, None)?;
        }
        let content_theme = theme.clone();
        let runtime = Rc::new(RefCell::new(None));
        register_readings(ctx, self.root.id(), &runtime)?;
        host.push_with::<CodeBlockContent, _>(move |content, ctx| {
            content.configure(ctx, &content_theme, &state, "Code output")?;
            if vertical {
                content.inner.inner.root.height(px(128.));
            }
            content.inner.inner.root.automation_id("code-content");
            content.inner.inner.viewport.automation_id("code-viewport");
            if rail {
                content.inner.inner.horizontal.automation_id("code-rail-x");
                content.inner.inner.vertical.automation_id("code-rail-y");
                content
                    .inner
                    .inner
                    .horizontal
                    .thumb_mut()
                    .automation_id("code-thumb-x");
                content
                    .inner
                    .inner
                    .vertical
                    .thumb_mut()
                    .automation_id("code-thumb-y");
            }
            let body = &mut content.inner.content_mut().inner;
            body.root.automation_id("code-body");
            body.text.automation_id("code-source");
            runtime.replace(Some(Reading {
                selection: content.selection(),
                scroll: content.scroll(),
                options: state.options.clone(),
            }));
            Ok(())
        })?;
        if section {
            let theme = theme.clone();
            host.push_with::<CodeBlockFooter, _>(move |footer, ctx| {
                footer.configure(ctx, &theme)?;
                footer.root.automation_id("code-footer");
                footer
                    .root
                    .handle()
                    .push_with::<Text, _>(|text, _| {
                        text.inherit_text_style().text("Rust · 5 lines".to_owned());
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
                Ok(())
            })?;
        }
        if vertical {
            actions(&host, &theme, &copy, None)?;
        }
        Ok(())
    }
}

#[derive(Clone)]
struct Reading {
    selection: TextSelectionHandle,
    scroll: ScrollAreaContext,
    options: StateCell<CodeBlockContentOptions>,
}
fn register_readings(
    ctx: &mut BuildContext,
    owner: gfx_ui_shadcn::gfx_ui::ids::ElementId,
    source: &Rc<RefCell<Option<Reading>>>,
) -> anyhow::Result<()> {
    for (id, label) in [
        ("code.select", "Select code"),
        ("code.end-x", "Scroll code to the end"),
        ("code.origin", "Scroll code to the start"),
        ("code.read", "Read code state"),
    ] {
        let source = source.clone();
        ctx.register_command(owner, &Command::new(id, label, move |_| {
            let read = source.borrow().clone().ok_or_else(|| anyhow::anyhow!("Code Block is mounting"))?;
            let s = read.scroll.snapshot()?;
            match id {
                "code.select" => read.selection.select_all(),
                "code.end-x" => { read.scroll.scroll_to(s.maximum().0, s.offset.1)?; }
                "code.origin" => { read.scroll.scroll_to(0., 0.)?; }
                _ => {
                    let options = read.options.get_val();
                    READING.lock().unwrap().replace(json!({
                        "scroll": [s.offset.0, s.offset.1], "maximum": [s.maximum().0, s.maximum().1],
                        "viewport": [s.viewport.0, s.viewport.1],
                        "wrap": options.wrap, "numbered": options.line_numbers,
                        "selected": read.selection.selected_text().unwrap_or_default(),
                    }));
                }
            }
            Ok(())
        }))?;
    }
    Ok(())
}

fn actions(
    host: &DynChildrenHandle,
    theme: &Theme,
    value: &State<String>,
    wrap: Option<StateCell<CodeBlockContentOptions>>,
) -> anyhow::Result<()> {
    let theme = theme.clone();
    let value = value.clone();
    host.push_with::<CodeBlockActions, _>(move |actions, ctx| {
        actions.configure(ctx, &theme)?;
        actions.root.automation_id("code-actions");
        let children = actions.root.handle();
        if let Some(wrap) = &wrap {
            let theme = theme.clone();
            let wrap = wrap.clone();
            let action_style = actions.button_style(&theme);
            children
                .push_with::<Button, _>(move |button, ctx| {
                    let wrap = wrap.clone();
                    button.configure_with_style(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: "Wrap",
                            size: ButtonSize::Xs,
                            variant: ButtonVariant::Ghost,
                            ..Default::default()
                        },
                        ButtonEvents::new(move |_| {
                            let mut options = wrap.get_val();
                            options.wrap = !options.wrap;
                            wrap.set(options);
                            Ok(())
                        }),
                        action_style.clone(),
                    )?;
                    button.root.automation_id("code-wrap");
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
        }
        let theme = theme.clone();
        let value = value.clone();
        children
            .push_with::<CodeBlockCopyButton, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &theme,
                    CodeBlockCopyButtonProps::new(&value),
                    ButtonEvents::default(),
                )?;
                button.button.root.automation_id("code-copy");
                Ok(())
            })
            .map_err(anyhow::Error::new)?;
        Ok(())
    })?;
    Ok(())
}

fn diff_content() -> (CodeBlockSource, String) {
    use CodeBlockLineVariant::*;
    let long = "    stale_path_with_a_very_long_unbroken_identifier_in_the_middle()";
    let first = CodeBlockLine {
        variant: Highlighted,
        spans: vec![
            CodeBlockSpan {
                color: Some(Color::rgb(127, 104, 216)),
                ..CodeBlockSpan::new("let")
            },
            CodeBlockSpan::new(" threshold = 0.25;"),
        ],
    };
    let lines = vec![
        first,
        CodeBlockLine::new(long).with_variant(Removed),
        CodeBlockLine::new("    use_local_history();").with_variant(Added),
        CodeBlockLine::new(""),
        CodeBlockLine::new("    Ok(())"),
    ];
    let copy = format!("let threshold = 0.25;\n{long}\n    use_local_history();\n\n    Ok(())");
    (lines.into(), copy)
}
