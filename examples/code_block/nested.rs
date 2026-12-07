use super::{Case, scene};
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        automation::UiAutomation,
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::MouseButton,
        layout::StyleExt,
        lib::tokio::time::sleep,
        macros::component,
        prelude::*,
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
};
use serde_json::{Value, json};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

static OUTER: Mutex<Option<Value>> = Mutex::new(None);
const TAIL: f32 = 200.0;

#[component(hierarchy:root {outer})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    outer: ScrollArea,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let case = Case::current();
        let vertical = case.kind == "vertical";
        let theme = case.theme();
        let (width, height) = if vertical { (500., 165.) } else { (461., 150.) };
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.outer.width(px(width)).height(px(height));
        self.outer.configure(
            ctx,
            &theme,
            ScrollAreaProps {
                horizontal_scrollbar: !vertical,
                accessible_name: "Outer scroll region",
                ..Default::default()
            },
        )?;
        self.outer
            .content_mut()
            .display(flex())
            .flex_direction(if vertical { flex_column() } else { flex_row() });
        let outer = self.outer.context();
        ctx.register_command(
            self.root.id(),
            &Command::new("code.read-outer", "Read outer scroll state", move |_| {
                let snapshot = outer.snapshot()?;
                OUTER.lock().unwrap().replace(json!({
                    "offset": if vertical { snapshot.offset.1 } else { snapshot.offset.0 },
                    "maximum": if vertical { snapshot.maximum().1 } else { snapshot.maximum().0 },
                }));
                Ok(())
            }),
        )?;
        let children = self.outer.content().handle();
        children.push_with::<scene::Scene, _>(move |scene, ctx| {
            scene.configure(ctx, &case)?;
            scene
                .root
                .width(px(width))
                .height(px(height))
                .flex_shrink(0.);
            Ok(())
        })?;
        children.push_with::<Rect, _>(move |space, _| {
            let (width, height) = if vertical { (1., TAIL) } else { (TAIL, 1.) };
            space.width(px(width)).height(px(height)).flex_shrink(0.);
            Ok(())
        })?;
        Ok(())
    }
}

async fn read(ui: &UiAutomation, axis: usize) -> anyhow::Result<Value> {
    ui.invoke_command("code.read").await?;
    ui.invoke_command("code.read-outer").await?;
    let inner = scene::READING.lock().unwrap().take().unwrap();
    let outer = OUTER.lock().unwrap().take().unwrap();
    Ok(json!({
        "inner": inner["scroll"][axis], "innerMaximum": inner["maximum"][axis],
        "outer": outer["offset"], "outerMaximum": outer["maximum"],
        "selected": inner["selected"],
    }))
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    let vertical = case.kind == "vertical";
    let axis = usize::from(vertical);
    ui.wait_for_id("code-viewport").visible().await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    let view = ui
        .find_by_id("code-viewport")
        .await?
        .snapshot()
        .await?
        .bounds;
    let point = |position: f32| {
        if vertical {
            (view.x + 48., view.y + position)
        } else {
            (view.x + position, view.y + 22.)
        }
    };
    let span = if vertical { view.height } else { view.width };
    ui.mouse_down_at(point(30.), MouseButton::Left).await?;
    let held = async {
        ui.move_mouse(point(span / 2.)).await?;
        let center = read(&ui, axis).await?;
        anyhow::ensure!(
            center["inner"].as_f64() == Some(0.0)
                && center["outer"].as_f64() == Some(0.0)
                && center["selected"].as_str().is_some_and(|s| !s.is_empty()),
            "Center drag moved a scrollport: {center}"
        );
        ui.move_mouse(point(span - 3.)).await?;
        let until = Instant::now() + Duration::from_secs(3);
        let end = loop {
            let state = read(&ui, axis).await?;
            if state["inner"] == state["innerMaximum"] && state["outer"] == state["outerMaximum"] {
                break state;
            }
            anyhow::ensure!(
                Instant::now() < until,
                "Selection did not reveal both scrollports: {state}"
            );
            sleep(Duration::from_millis(16)).await;
        };
        anyhow::ensure!(
            end["outer"].as_f64() == Some(f64::from(TAIL)),
            "Unexpected outer scroll extent: {end}"
        );
        anyhow::ensure!(
            end["selected"].as_str().unwrap().len() > center["selected"].as_str().unwrap().len(),
            "Selection did not follow scroll: {end}"
        );
        Ok::<_, anyhow::Error>((center, end))
    }
    .await;
    ui.mouse_up(MouseButton::Left).await?;
    let (center, end) = held?;
    let released = read(&ui, axis).await?;
    sleep(Duration::from_millis(160)).await;
    anyhow::ensure!(
        released == read(&ui, axis).await?,
        "Selection changed after release"
    );
    let receipt = json!({"center": center, "end": end, "released": released});
    std::fs::write(
        format!("artifacts/native-code-block-nested-{}.json", case.key()),
        serde_json::to_vec(&receipt)?,
    )?;
    println!("Nested Code Block selection for {}", case.key());
    Ok(())
}
