//! Actual Marker parts, retained geometry and native custom-root activation.
use gfx_ui_shadcn::{
    data::{DataAttributes, SourceElement},
    gfx_ui::{
        Color,
        build::{BuildContext, Widget},
        elements::{DynChildren, GeometryHandle, Rect, Svg, SvgDocument, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::SemanticRole,
        text::{TextSpanStyle, TextWeight},
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    marker::{
        Marker, MarkerContent, MarkerIcon, MarkerProps, MarkerRender, MarkerSurface, MarkerVariant,
    },
    prose::{
        InlineContent, InlineLink, InlineNode, InlineText, InlineWidget, TextLink, TextLinkEvents,
        TextLinkProps,
    },
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};
const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 3v18M3 12h18"/></svg>"#;
type NamedGeometry = Rc<RefCell<Vec<(String, GeometryHandle)>>>;
#[derive(Clone)]
pub struct Fixture {
    pub variant: StateCell<MarkerVariant>,
    direction: StateCell<LayoutDirection>,
    pub presses: StateCell<u32>,
    link_presses: StateCell<u32>,
    inline_presses: StateCell<u32>,
    boxes: NamedGeometry,
    lines: NamedGeometry,
}
impl Default for Fixture {
    fn default() -> Self {
        Self {
            variant: StateCell::new(MarkerVariant::Separator),
            direction: StateCell::new(LayoutDirection::Ltr),
            presses: StateCell::new(0),
            link_presses: StateCell::new(0),
            inline_presses: StateCell::new(0),
            boxes: Default::default(),
            lines: Default::default(),
        }
    }
}
impl Fixture {
    fn record(
        &self,
        ctx: &mut BuildContext,
        name: &str,
        widget: &mut impl StyleExt,
    ) -> anyhow::Result<()> {
        widget.automation_id(name);
        self.boxes
            .borrow_mut()
            .push((name.to_owned(), widget.geometry_handle(ctx)?));
        Ok(())
    }
    fn lines(
        &self,
        ctx: &mut BuildContext,
        name: &str,
        marker: &mut MarkerRender<impl MarkerSurface>,
    ) -> anyhow::Result<()> {
        for (side, line) in [("before", &mut marker.before), ("after", &mut marker.after)] {
            self.lines
                .borrow_mut()
                .push((format!("{name}-{side}"), line.geometry_handle(ctx)?));
        }
        Ok(())
    }
    pub fn apply(&self, variant: MarkerVariant) {
        self.variant.set(variant);
    }
    pub fn read(&self, ctx: &BuildContext) -> anyhow::Result<Value> {
        let read = |readers: &NamedGeometry, required: bool| -> anyhow::Result<Vec<Value>> {
            readers
                .borrow()
                .iter()
                .map(|(name, reader)| {
                    let Some(g) = reader.snapshot(ctx.tree)? else {
                        anyhow::ensure!(!required, "Missing committed Marker geometry for {name}");
                        return Ok(json!({"name":name,"box":null}));
                    };
                    let b = g.transform.transform_rect_bbox(g.border_box);
                    Ok(json!({"name":name,"x":b.x0,"y":b.y0,"width":b.width(),"height":b.height()}))
                })
                .collect()
        };
        Ok(json!({
            "boxes": read(&self.boxes, true)?,
            "lines": read(&self.lines, false)?,
            "state": {
                "variant": self.variant.get_val().as_str(),
                "presses": self.presses.get_val(),
                "linkPresses": self.link_presses.get_val(),
                "inlinePresses": self.inline_presses.get_val(),
                "direction": match self.direction.get_val() {
                    LayoutDirection::Ltr => "ltr",
                    LayoutDirection::Rtl => "rtl",
                },
            },
        }))
    }
}
#[component(hierarchy:root { label })]
struct InlineButton {
    #[child]
    root: Rect,
    #[child]
    label: Text,
}

fn text(
    content: &mut MarkerContent,
    ctx: &mut BuildContext,
    theme: &Theme,
    nodes: Vec<InlineNode>,
) -> anyhow::Result<()> {
    text_with_widgets(content, ctx, theme, nodes, [])
}

fn text_with_widgets(
    content: &mut MarkerContent,
    ctx: &mut BuildContext,
    theme: &Theme,
    nodes: Vec<InlineNode>,
    widgets: impl IntoIterator<Item = InlineWidget> + 'static,
) -> anyhow::Result<()> {
    content.configure(ctx)?;
    let t = theme.clone();
    let scope = content.prose();
    content
        .root
        .handle()
        .push_with::<InlineText, _>(move |text, ctx| {
            text.configure_with_widgets(
                ctx,
                &t,
                scope.as_ref(),
                InlineContent::new(nodes)?,
                TextLinkEvents::new(|_, _| Ok(())),
                widgets,
            )?;
            Ok(())
        })?;
    Ok(())
}
#[component(hierarchy:root {icon content})]
struct ExampleMarker {
    #[child]
    root: Marker,
    #[child]
    icon: MarkerIcon,
    #[child]
    content: MarkerContent,
}
impl ExampleMarker {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        f: &Fixture,
        variant: MarkerVariant,
        width: u32,
        kind: &str,
    ) -> anyhow::Result<()> {
        let name = format!("{}-{width}-{kind}", variant.as_str());
        self.root.configure(
            ctx,
            theme,
            MarkerProps {
                variant,
                ..Default::default()
            },
        )?;
        if kind == "icon" {
            self.icon.configure(ctx, Some(SVG))?;
            self.icon
                .glyph
                .semantic_role(SemanticRole::Image)
                .accessible_name("Decorative marker icon");
            f.record(ctx, &format!("{name}-icon"), self.icon.as_mut())?;
        } else {
            self.icon
                .display(gfx_ui_shadcn::gfx_ui::lib::taffy::Display::None);
        }
        text(
            &mut self.content,
            ctx,
            theme,
            vec![InlineNode::text(match kind {
                "wrap" => "An update is available for this workspace.",
                "word" => "abcdefghijklmnopqrstuvwxyz0123456789abcdefghij",
                _ => "New messages",
            })],
        )?;
        f.record(ctx, &name, self.root.as_mut())?;
        f.lines(ctx, &name, self.root.as_mut())?;
        f.record(ctx, &format!("{name}-content"), self.content.as_mut())?;
        Ok(())
    }
}
#[component(hierarchy:root {wide narrow})]
struct Row {
    #[child]
    root: Rect,
    #[child]
    wide: DynChildren,
    #[child]
    narrow: DynChildren,
}
impl Row {
    fn configure(
        &mut self,
        _ctx: &mut BuildContext,
        theme: &Theme,
        f: &Fixture,
        variant: MarkerVariant,
    ) -> anyhow::Result<()> {
        self.root
            .color(gfx_ui_shadcn::gfx_ui::Color::TRANSPARENT)
            .gap(px(24.))
            .align_items(align_start());
        for (column, width) in [(&mut self.wide, 320), (&mut self.narrow, 112)] {
            column
                .width(px(width as f32))
                .flex_direction(flex_column())
                .gap(px(12.));
            column
                .surface_mut()
                .color(gfx_ui_shadcn::gfx_ui::Color::TRANSPARENT);
            for kind in ["plain", "icon", "wrap", "word"] {
                let t = theme.clone();
                let f = f.clone();
                column
                    .handle()
                    .push_with::<ExampleMarker, _>(move |m, ctx| {
                        m.configure(ctx, &t, &f, variant, width, kind)?;
                        Ok(())
                    })?;
            }
        }
        Ok(())
    }
}
#[component(hierarchy:root {content})]
struct Plain {
    #[child]
    root: Marker,
    #[child]
    content: MarkerContent,
}
impl Plain {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        f: &Fixture,
        name: &str,
        variant: MarkerVariant,
        nodes: Vec<InlineNode>,
    ) -> anyhow::Result<()> {
        self.root.configure(
            ctx,
            theme,
            MarkerProps {
                variant,
                ..Default::default()
            },
        )?;
        self.root.width(px(320.));
        text(&mut self.content, ctx, theme, nodes)?;
        f.record(ctx, name, self.root.as_mut())?;
        f.lines(ctx, name, self.root.as_mut())?;
        f.record(ctx, &format!("{name}-content"), self.content.as_mut())?;
        Ok(())
    }
}
#[component(hierarchy:root {inner {content}})]
struct Nested {
    #[child]
    root: Marker,
    #[child]
    inner: Marker,
    #[child]
    content: MarkerContent,
}
#[component(hierarchy:root { content })]
struct AuthoredButton {
    #[child]
    root: MarkerRender<Rect>,
    #[child]
    content: MarkerContent,
}

#[component(hierarchy:root { caption })]
struct AuthoredLink {
    #[child]
    root: DataAttributes<MarkerRender<Rect>>,
    #[child]
    caption: MarkerContent,
}

#[derive(Clone, Copy)]
enum LinkKind {
    Placeholder,
    SemanticRole,
}

impl AuthoredLink {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        fixture: &Fixture,
        kind: LinkKind,
    ) -> anyhow::Result<()> {
        let (id, label, tag) = match kind {
            LinkKind::Placeholder => ("anchor-placeholder", "Old files", SourceElement::Link),
            LinkKind::SemanticRole => ("semantic-link", "Role label", SourceElement::Other),
        };
        self.root.set_source_element(ctx, Some(tag))?;
        self.root
            .root
            .configure(ctx, theme, MarkerProps::default())?;
        text(&mut self.caption, ctx, theme, vec![InlineNode::text(label)])?;
        fixture.record(ctx, id, self.root.root.root.as_mut())?;
        fixture.record(ctx, &format!("{id}-label"), self.caption.as_mut())?;
        fixture.lines(ctx, id, self.root.root.as_mut())?;
        let root = self.root.root.root.as_mut();
        match kind {
            LinkKind::SemanticRole => {
                root.semantic_role(SemanticRole::Link)
                    .accessible_name(label);
                root.interaction_handle().set_focus_target(true);
            }
            LinkKind::Placeholder => {}
        }
        Ok(())
    }
}

#[component(hierarchy:root {page {
    rows live_direction { live {live_icon live_content} } links button standalone outer
    icons { icons_marker { icon_wrapper { automatic_icon sized_icon } } standalone_icon { standalone_glyph } }
    mixed_content anchor_stack { action_link anchor_placeholder semantic_link }
}})]
pub struct Case {
    #[child]
    pub root: Rect,
    #[child]
    page: Rect,
    #[child]
    rows: DynChildren,
    #[child]
    live_direction: LayoutDirectionProvider<Rect>,
    #[child]
    live: Marker,
    #[child]
    live_icon: MarkerIcon,
    #[child]
    live_content: MarkerContent,
    #[child]
    links: Plain,
    #[child]
    button: AuthoredButton,
    #[child]
    standalone: MarkerContent,
    #[child]
    outer: Nested,
    #[child]
    icons: Rect,
    #[child]
    icons_marker: Marker,
    #[child]
    icon_wrapper: Rect,
    #[child]
    automatic_icon: Svg,
    #[child]
    sized_icon: Svg,
    #[child]
    standalone_icon: MarkerIcon,
    #[child]
    standalone_glyph: Svg,
    #[child]
    mixed_content: MarkerContent,
    #[child]
    anchor_stack: Rect,
    #[child]
    action_link: MarkerRender<TextLink>,
    #[child]
    anchor_placeholder: AuthoredLink,
    #[child]
    semantic_link: AuthoredLink,
    #[default(Fixture::default())]
    pub fixture: Fixture,
    #[default(State::new(String::new()))]
    readout: State<String>,
}
impl Case {
    fn configure_icons(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        const BOX_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="currentColor" d="M6 6h12v12H6z"/></svg>"#;
        self.icons
            .color(Color::TRANSPARENT)
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.));
        self.icons_marker
            .configure(ctx, theme, MarkerProps::default())?;
        self.icons_marker.width(px(320.));
        self.icon_wrapper.color(Color::TRANSPARENT);
        self.standalone_icon.configure(ctx, None)?;
        let document = SvgDocument::parse(BOX_ICON, Color::BLACK)?;
        self.automatic_icon.document(document.clone());
        self.sized_icon
            .document(document.clone())
            .width(px(22.))
            .height(px(10.));
        self.standalone_glyph.document(document);
        self.fixture
            .record(ctx, "authored-icons", self.icons_marker.as_mut())?;
        self.fixture
            .lines(ctx, "authored-icons", self.icons_marker.as_mut())?;
        self.fixture
            .record(ctx, "automatic-icon", self.automatic_icon.as_mut())?;
        self.fixture
            .record(ctx, "sized-icon", self.sized_icon.as_mut())?;
        self.fixture
            .record(ctx, "standalone-icon", self.standalone_icon.as_mut())?;
        self.fixture
            .record(ctx, "standalone-icon-glyph", self.standalone_glyph.as_mut())?;
        Ok(())
    }

    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<()> {
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .flex_direction(flex_column())
            .color(gfx_ui_shadcn::gfx_ui::Color::WHITE)
            .automation_id("marker-case")
            .semantic_value(&self.readout);
        self.page
            .width(px(900.))
            .min_height(px(1000.))
            .pad(px(24.))
            .gap(px(20.))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        ctx.provide_text_style(
            self.root.id(),
            gfx_ui_shadcn::gfx_ui::text::TextStyle {
                font_size: Some(14.),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        theme.provide_text_style(ctx, self.page.id())?;
        self.rows.flex_direction(flex_column()).gap(px(20.));
        self.rows
            .surface_mut()
            .color(gfx_ui_shadcn::gfx_ui::Color::TRANSPARENT);
        for variant in [
            MarkerVariant::Default,
            MarkerVariant::Separator,
            MarkerVariant::Border,
        ] {
            let t = theme.clone();
            let f = self.fixture.clone();
            self.rows.handle().push_with::<Row, _>(move |row, ctx| {
                row.configure(ctx, &t, &f, variant)?;
                Ok(())
            })?;
        }
        self.live_direction
            .configure(ctx, &self.fixture.direction)?;
        self.live_direction
            .root
            .width(px(320.))
            .flex_direction(flex_column())
            .color(Color::TRANSPARENT);
        self.live.configure(
            ctx,
            theme,
            MarkerProps {
                variant_source: Some(&self.fixture.variant),
                ..Default::default()
            },
        )?;
        self.live_icon.configure(ctx, Some(SVG))?;
        self.live_icon
            .glyph
            .semantic_role(SemanticRole::Image)
            .accessible_name("Decorative marker icon");
        text(
            &mut self.live_content,
            ctx,
            theme,
            vec![InlineNode::text("Live marker")],
        )?;
        self.fixture.record(ctx, "live", self.live.as_mut())?;
        self.fixture.lines(ctx, "live", self.live.as_mut())?;
        self.fixture
            .record(ctx, "live-icon", self.live_icon.as_mut())?;
        self.fixture
            .record(ctx, "live-content", self.live_content.as_mut())?;
        self.links.configure(
            ctx,
            theme,
            &self.fixture,
            "links",
            MarkerVariant::Separator,
            vec![
                InlineNode::text("Read "),
                InlineNode::Link(InlineLink {
                    id: "details-link".into(),
                    href: Some("#details".into()),
                    accessible_name: None,
                    children: vec![InlineNode::text("the details")],
                }),
            ],
        )?;
        self.button.root.configure(
            ctx,
            theme,
            MarkerProps {
                variant: MarkerVariant::Border,
                ..Default::default()
            },
        )?;
        self.button.root.width(px(320.));
        text(
            &mut self.button.content,
            ctx,
            theme,
            vec![InlineNode::text("Interactive marker")],
        )?;
        self.fixture
            .record(ctx, "button", self.button.root.root.as_mut())?;
        self.fixture
            .lines(ctx, "button", self.button.root.as_mut())?;
        self.fixture
            .record(ctx, "button-content", self.button.content.as_mut())?;
        let button = self.button.root.root.as_mut();
        button
            .semantic_role(SemanticRole::Button)
            .accessible_name("Interactive marker");
        let presses = self.fixture.presses.clone();
        button.on_activated(ctx, move |_| {
            presses.set(presses.get_val() + 1);
            Ok(())
        });
        text(
            &mut self.standalone,
            ctx,
            theme,
            vec![InlineNode::text(
                "Standalone content without a Marker ancestor.",
            )],
        )?;
        self.standalone.width(px(112.));
        self.fixture
            .record(ctx, "standalone", self.standalone.as_mut())?;
        self.outer.root.configure(
            ctx,
            theme,
            MarkerProps {
                variant: MarkerVariant::Separator,
                ..Default::default()
            },
        )?;
        self.outer.root.width(px(320.));
        self.outer
            .inner
            .configure(ctx, theme, MarkerProps::default())?;
        text(
            &mut self.outer.content,
            ctx,
            theme,
            vec![InlineNode::text("Nested marker")],
        )?;
        self.fixture
            .record(ctx, "outer", self.outer.root.as_mut())?;
        self.fixture.lines(ctx, "outer", self.outer.root.as_mut())?;
        self.fixture
            .record(ctx, "nested", self.outer.inner.as_mut())?;
        self.fixture
            .lines(ctx, "nested", self.outer.inner.as_mut())?;
        self.fixture
            .record(ctx, "nested-content", self.outer.content.as_mut())?;
        self.configure_icons(ctx, theme)?;
        self.mixed_content.width(px(248.));
        let link = |id: &str, label| {
            InlineNode::Link(InlineLink {
                id: id.into(),
                href: Some(format!("#{id}")),
                accessible_name: None,
                children: vec![InlineNode::text(label)],
            })
        };
        let inline_fixture = self.fixture.clone();
        let tokens = theme.tokens.get_val();
        let inline_button = InlineWidget::with_text_baseline::<InlineButton, _>(
            "inline-button",
            move |button, ctx| {
                button
                    .root
                    .width(px(40.))
                    .height(px(20.))
                    .align_items(align_center())
                    .justify_content(justify_center())
                    .color(tokens.muted)
                    .semantic_role(SemanticRole::Button)
                    .accessible_name("Info");
                button
                    .label
                    .text("Info".to_owned())
                    .color(gfx_ui_shadcn::gfx_ui::Brush::Solid(tokens.foreground));
                inline_fixture.record(ctx, "inline-button", button.as_mut())?;
                let presses = inline_fixture.inline_presses.clone();
                button.root.on_activated(ctx, move |_| {
                    presses.set(presses.get_val() + 1);
                    Ok(())
                });
                Ok(())
            },
            |button| Some(button.label.as_ref()),
        );
        text_with_widgets(
            &mut self.mixed_content,
            ctx,
            theme,
            vec![
                InlineNode::styled(
                    "Ready",
                    TextSpanStyle {
                        weight: Some(TextWeight::BOLD),
                        ..Default::default()
                    },
                ),
                InlineNode::text(" for review. "),
                link("open-summary", "Open summary"),
                InlineNode::Break,
                InlineNode::text("See "),
                InlineNode::Widget("inline-button".to_owned()),
                InlineNode::text(" "),
                InlineNode::Group(vec![link("release-notes", "release notes")]),
                InlineNode::text(" next."),
            ],
            [inline_button],
        )?;
        self.fixture
            .record(ctx, "mixed-content", self.mixed_content.as_mut())?;

        self.anchor_stack
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(560.))
            .inset_top(px(36.))
            .width(px(260.))
            .flex_direction(flex_column())
            .gap(px(12.));
        let presses = self.fixture.link_presses.clone();
        self.action_link.root.configure(
            ctx,
            theme,
            None,
            TextLinkProps {
                label: "View files",
                href: Some("#files"),
                accessible_name: None,
            },
            TextLinkEvents::new(move |_, _| {
                presses.set(presses.get_val() + 1);
                Ok(())
            }),
        )?;
        self.action_link
            .configure(ctx, theme, MarkerProps::default())?;
        self.fixture
            .record(ctx, "anchor-root", self.action_link.root.root.as_mut())?;
        self.fixture.record(
            ctx,
            "anchor-root-label",
            self.action_link.root.label.as_mut(),
        )?;
        self.fixture
            .lines(ctx, "anchor-root", self.action_link.as_mut())?;
        self.anchor_placeholder
            .configure(ctx, theme, &self.fixture, LinkKind::Placeholder)?;
        self.semantic_link
            .configure(ctx, theme, &self.fixture, LinkKind::SemanticRole)?;

        let mut commands = Vec::new();
        for (name, direction) in [("ltr", LayoutDirection::Ltr), ("rtl", LayoutDirection::Rtl)] {
            let source = self.fixture.direction.clone();
            commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
                format!("marker.{name}"),
                "Change Marker direction",
                move |_| {
                    source.set_if_changed(direction);
                    Ok(())
                },
            ));
        }
        for variant in [
            MarkerVariant::Default,
            MarkerVariant::Separator,
            MarkerVariant::Border,
        ] {
            let f = self.fixture.clone();
            commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
                format!("marker.{}", variant.as_str()),
                "Change Marker variant",
                move |_| {
                    f.apply(variant);
                    Ok(())
                },
            ));
        }
        let (f, readout) = (self.fixture.clone(), self.readout.clone());
        commands.push(gfx_ui_shadcn::gfx_ui::Command::new(
            "marker.read",
            "Read Marker",
            move |event| {
                let ctx = event.build_context()?;
                readout.set_if_changed(f.read(&ctx)?.to_string());
                Ok(())
            },
        ));
        let id = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in &commands {
                ctx.register_command(id, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}
