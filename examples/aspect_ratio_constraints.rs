//! Measure the native AspectRatio and stock Taffy against the pinned browser oracle.
use anyhow::{Context, Result, bail, ensure};
use gfx_ui_shadcn::{
    aspect_ratio::AspectRatio,
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        lib::taffy::{
            AlignItems, AvailableSpace, BoxSizing, Dimension, Display, FlexDirection, Layout,
            Overflow, Position, Size, TaffyTree,
        },
        macros::component,
        prelude::px,
        testing::{semantic_snapshot, with_build_context},
    },
};
use serde_json::{Value, json};
use std::path::Path;

#[component(hierarchy:parent {aspect})]
struct Fixture {
    #[child]
    parent: Rect,
    #[child]
    aspect: AspectRatio,
}

fn number(value: &Value) -> Result<f32> {
    Ok(value.as_f64().context("expected a numeric CSS length")? as f32)
}

fn dimension(value: &Value) -> Result<Dimension> {
    if let Some(keyword) = value.as_str() {
        return Ok(match keyword {
            "auto" => Dimension::auto(),
            "min-content" => Dimension::min_content(),
            "max-content" => Dimension::max_content(),
            "fit-content" => Dimension::fit_content(),
            percentage if percentage.ends_with('%') => {
                let value: f32 = percentage.strip_suffix('%').unwrap().parse()?;
                Dimension::percent(value / 100.0)
            }
            _ => bail!("unknown CSS dimension {keyword}"),
        });
    }
    Ok(Dimension::length(number(value)?))
}

fn apply<W: StyleExt>(widget: &mut W, style: &Value) -> Result<()> {
    let style = style.as_object().context("expected a declaration object")?;
    for (name, value) in style {
        match name.as_str() {
            "width" => {
                widget.width(dimension(value)?);
            }
            "height" => {
                widget.height(dimension(value)?);
            }
            "minWidth" => {
                widget.min_width(px(number(value)?));
            }
            "maxWidth" => {
                widget.max_width(px(number(value)?));
            }
            "minHeight" => {
                widget.min_height(px(number(value)?));
            }
            "maxHeight" => {
                widget.max_height(px(number(value)?));
            }
            "padding" => {
                widget.pad(px(number(value)?));
            }
            "top" => {
                widget.inset_top(px(number(value)?));
            }
            "borderWidth" => {
                ensure!(style.get("borderStyle").and_then(Value::as_str) == Some("solid"));
                widget.border(px(number(value)?));
            }
            "borderStyle" if value.as_str() == Some("solid") => {}
            "boxSizing" if value.as_str() == Some("content-box") => {
                widget.box_sizing(BoxSizing::ContentBox);
            }
            "position" if value.as_str() == Some("absolute") => {
                widget.position(Position::Absolute);
            }
            "alignItems" if value.as_str() == Some("flex-start") => {
                widget.align_items(AlignItems::FLEX_START);
            }
            "display" => {
                widget.display(match value.as_str() {
                    Some("flex") => Display::Flex,
                    Some("grid") => Display::Grid,
                    _ => bail!("unknown CSS display {value}"),
                });
            }
            "flexDirection" => {
                widget.flex_direction(match value.as_str() {
                    Some("column") => FlexDirection::Column,
                    Some("row") => FlexDirection::Row,
                    _ => bail!("unknown CSS flex direction {value}"),
                });
            }
            "overflow" => {
                let overflow = match value.as_str() {
                    Some("clip") => Overflow::Clip,
                    Some("hidden") => Overflow::Hidden,
                    _ => bail!("unknown CSS overflow {value}"),
                };
                widget.overflow_x(overflow).overflow_y(overflow);
            }
            _ => bail!("unknown CSS declaration {name}={value}"),
        }
    }
    Ok(())
}

fn bounds(layout: &Layout, x: f32, y: f32) -> Value {
    json!({
        "x": x + layout.location.x,
        "y": y + layout.location.y,
        "width": layout.size.width,
        "height": layout.size.height,
    })
}

fn stock_layout(ctx: &BuildContext<'_>, fixture: &Fixture) -> Result<Value> {
    let parent = ctx.tree.node(fixture.parent.id())?;
    let aspect = ctx.tree.node(fixture.aspect.id())?;
    let mut tree = TaffyTree::<()>::new();
    tree.disable_rounding();
    let children = aspect
        .child_ids()
        .map(|id| Ok(tree.new_leaf(ctx.tree.node(id)?.style().clone())?))
        .collect::<Result<Vec<_>>>()?;
    let aspect = tree.new_with_children(aspect.style().clone(), &children)?;
    let parent = tree.new_with_children(parent.style().clone(), &[aspect])?;
    tree.compute_layout(
        parent,
        Size {
            width: AvailableSpace::Definite(960.0),
            height: AvailableSpace::Definite(800.0),
        },
    )?;
    let layout = tree.layout(aspect)?;
    let origin = layout.location;
    let children = children
        .into_iter()
        .map(|id| Ok(bounds(tree.layout(id)?, origin.x, origin.y)))
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"root": bounds(layout, 0.0, 0.0), "children": children}))
}

fn measure(ctx: &mut BuildContext<'_>, case: &Value) -> Result<Value> {
    let id = case["id"].as_str().context("missing case ID")?;
    let ratio = match case["ratio"].as_str() {
        Some(text) => text.parse()?,
        None => number(&case["ratio"])?,
    };
    let mut fixture = Fixture::build(ctx)?;
    fixture.parent.display(Display::Block);
    apply(fixture.parent.as_mut(), &case["parent"])?;
    fixture.aspect.configure(ratio);
    apply(fixture.aspect.root.as_mut(), &case["root"])?;
    let children = case["children"].as_array().context("missing children")?;
    for child in children {
        let style = child.clone();
        fixture
            .aspect
            .root
            .handle()
            .push_with::<Rect, _>(move |child, _| {
                child.display(Display::Block);
                apply(child.as_mut(), &style)?;
                Ok(())
            })?;
    }
    semantic_snapshot(fixture.as_mut(), ctx, (960.0, 800.0))?;
    let aspect = ctx.tree.node(fixture.aspect.id())?;
    let layout = aspect.layout();
    let origin = layout.location;
    let children = aspect
        .child_ids()
        .map(|id| Ok(bounds(ctx.tree.node(id)?.layout(), origin.x, origin.y)))
        .collect::<Result<Vec<_>>>()?;
    let mut result = json!({"root": bounds(layout, 0.0, 0.0), "children": children});
    let stock = stock_layout(ctx, fixture.as_ref())?;
    ensure!(
        result == stock,
        "{id}: gfx_ui {result} differs from stock Taffy {stock}"
    );
    result["id"] = json!(id);
    fixture.drop_widget(ctx)?;
    Ok(result)
}

fn main() -> Result<()> {
    let cases: Vec<Value> =
        serde_json::from_slice(&std::fs::read("reference/aspect-ratio-cases.json")?)?;
    let results = with_build_context(|ctx| {
        cases
            .iter()
            .map(|case| measure(ctx, case).with_context(|| format!("measuring {}", case["id"])))
            .collect::<Result<Vec<_>>>()
    })?;
    let output = Path::new("artifacts/native-aspect-ratio.json");
    std::fs::create_dir_all(output.parent().unwrap())?;
    std::fs::write(output, serde_json::to_vec_pretty(&results)?)?;
    println!("{} native AspectRatio cases recorded", results.len());
    Ok(())
}
