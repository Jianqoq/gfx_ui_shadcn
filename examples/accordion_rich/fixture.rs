use gfx_ui_shadcn::{
    accordion::{
        Accordion, AccordionContent, AccordionContentProps, AccordionEvents, AccordionItem,
        AccordionItemEvents, AccordionItemProps, AccordionState, AccordionTrigger,
        AccordionTriggerProps,
    },
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self, Brush,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        errors::Result,
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::{TextSpanStyle, TextStyle, TextWeight},
        var::{State, StateCell},
    },
    input::{Input, InputEvents, InputProps, InputState},
    prose::{InlineContent, InlineLink, InlineNode, InlineText, Paragraph, TextLinkEvents},
    style::Style,
    theme::{Mode, Theme},
};
pub fn profile() -> (Style, Mode) {
    (
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        },
        if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        },
    )
}
fn link(id: &str, href: Option<&str>, label: &str) -> InlineNode {
    InlineNode::Link(InlineLink {
        id: id.into(),
        href: href.map(str::to_owned),
        accessible_name: None,
        children: vec![InlineNode::text(label)],
    })
}
fn first() -> anyhow::Result<InlineContent> {
    InlineContent::new([
        InlineNode::text("Read "),
        link(
            "guide",
            Some("#guide"),
            "the replay guide and complete execution notes covering orders, fills and fees",
        ),
        InlineNode::text(" before placing an order. "),
        InlineNode::styled(
            "Fills remain visible.",
            TextSpanStyle {
                weight: Some(TextWeight(700)),
                ..Default::default()
            },
        ),
    ])
}
fn second() -> anyhow::Result<InlineContent> {
    InlineContent::new([
        InlineNode::text("Open "),
        link("orders", Some("#orders"), "order history"),
        InlineNode::text(" or read "),
        link("placeholder", None, "the placeholder"),
        InlineNode::text(" without leaving this page."),
    ])
}
#[component(hierarchy:root {trigger panel})]
struct Disclosure {
    #[child]
    root: Rect,
    #[child]
    trigger: AccordionTrigger,
    #[child]
    panel: AccordionContent,
}
#[component(hierarchy:root {first second editor})]
struct RichBody {
    #[child]
    root: Rect,
    #[child]
    first: Paragraph<InlineText>,
    #[child]
    second: Paragraph<InlineText>,
    #[child]
    editor: Input,
}
#[component(hierarchy:root {heading keep accordion {details other disabled} status},initialize:initialize,prepare:prepare)]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    keep: Button,
    #[child]
    accordion: Accordion,
    #[child]
    details: AccordionItem<Disclosure>,
    #[child]
    other: AccordionItem<Disclosure>,
    #[child]
    disabled: AccordionItem<Disclosure>,
    #[child]
    status: Text,
    #[default(AccordionState::new(vec!["details".into()]))]
    state: AccordionState,
    #[default(StateCell::new(0u32))]
    count: StateCell<u32>,
    #[default(State::new(String::new()))]
    status_text: State<String>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let (style, mode) = profile();
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.root.id())?;
        ctx.provide_text_style(
            self.root.id(),
            TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .flex_direction(flex_column())
            .gap(px(16.))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Accordion rich content".to_owned())
            .font_size(16.)
            .line_height(24.)
            .weight(TextWeight::MEDIUM);
        let keep = self.state.keep_mounted.clone();
        self.keep.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Keep body",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                keep.set(!keep.get_val());
                Ok(())
            }),
        )?;
        self.keep
            .align_self(Some(align_start()))
            .automation_id("keep");
        self.accordion
            .configure(ctx, &self.state, AccordionEvents::default())?;
        self.accordion.automation_id("accordion");
        for (item, id, label) in [
            (&mut self.details, "details", "Replay settings · editable"),
            (&mut self.other, "other", "Another section"),
            (&mut self.disabled, "disabled", "Disabled section"),
        ] {
            let disabled = StateCell::new(id == "disabled");
            item.configure(
                ctx,
                &theme,
                &self.accordion.context(),
                AccordionItemProps {
                    value: Some(id),
                    disabled: Some(&disabled),
                },
                AccordionItemEvents::default(),
            )?;
            item.content
                .root
                .display(gfx_ui::lib::taffy::Display::Block);
            item.content.trigger.configure(
                ctx,
                &theme,
                &item.context(),
                AccordionTriggerProps {
                    label: if id == "details" { "" } else { label },
                    accessible_name: (id == "details").then_some(label),
                    has_custom_content: id == "details",
                    ..Default::default()
                },
            )?;
            item.content
                .trigger
                .button_mut()
                .automation_id(if id == "details" {
                    "trigger"
                } else if id == "other" {
                    "trigger-other"
                } else {
                    "trigger-disabled"
                });
            if id == "other" {
                item.content.panel.configure::<Paragraph, _>(
                    ctx,
                    &theme,
                    &item.context(),
                    AccordionContentProps::default(),
                    |body, ctx| {
                        body.configure(ctx, None)?;
                        body.content.text("Second body.".to_owned());
                        Ok(())
                    },
                )?;
            }
        }
        let caption_theme = theme.clone();
        self.details
            .content
            .trigger
            .content_mut()
            .handle()
            .push_with::<InlineText, _>(move |caption, ctx| {
                caption.configure(
                    ctx,
                    &caption_theme,
                    None,
                    InlineContent::new([
                        InlineNode::styled(
                            "Replay",
                            TextSpanStyle {
                                weight: Some(TextWeight(700)),
                                ..Default::default()
                            },
                        ),
                        InlineNode::text(" settings · editable"),
                    ])?,
                    TextLinkEvents::default(),
                )?;
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        self.details.content.panel.automation_id("panel");
        let body_theme = theme.clone();
        let count = self.count.clone();
        self.details.content.panel.configure::<RichBody, _>(
            ctx,
            &theme,
            &self.details.context(),
            AccordionContentProps::default(),
            move |body, ctx| {
                body.root
                    .display(gfx_ui::lib::taffy::Display::Block)
                    .width(px(420.))
                    .max_width(pct(100.))
                    .automation_id("body");
                let route = count.clone();
                let events = TextLinkEvents::new(move |_, _| {
                    route.set(route.get_val() + 1);
                    Ok(())
                });
                for (paragraph, id, nodes) in [
                    (&mut body.first, "paragraph-first", first()?),
                    (&mut body.second, "paragraph-second", second()?),
                ] {
                    // Deliberately supply no Panel context. The source descendant rule must apply
                    // through actual native ancestry, including a typed inline formatter child.
                    paragraph.configure(ctx, None)?;
                    paragraph.automation_id(id);
                    ctx.provide_text_style(
                        paragraph.id(),
                        TextStyle {
                            color: Some(Brush::Solid(body_theme.tokens.get_val().muted_foreground)),
                            ..Default::default()
                        },
                    )?;
                    paragraph
                        .content
                        .configure(ctx, &body_theme, None, nodes, events.clone())?;
                }
                body.editor.configure(
                    ctx,
                    &body_theme,
                    &InputState::new("Fresh value"),
                    InputProps::default(),
                    InputEvents::default(),
                )?;
                body.editor.width(px(260.)).automation_id("editor");
                Ok(())
            },
        )?;
        self.status
            .text(&self.status_text)
            .semantic_value(&self.status_text)
            .height(px(20.))
            .color(theme.tokens.get_val().muted_foreground)
            .automation_id("status");
        Ok(())
    }
    fn prepare(&mut self, _: &mut BuildContext) -> Result<()> {
        self.status_text.set_if_changed(format!(
            "Retention {} · {} navigations",
            if self.state.keep_mounted.get_val() {
                "on"
            } else {
                "off"
            },
            self.count.get_val()
        ));
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
