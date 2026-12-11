//! Records intermediate logical offsets through the ordinary native keyboard route.
use super::*;
use gfx_ui::input::{KeyInput, ModifiersState};
use std::time::Instant;

pub(super) struct NestedSpace {
    pub before: [f32; 2],
    after: [f32; 2],
    modifiers: ModifiersState,
}

pub(super) fn nested_space(operation: &str) -> Option<NestedSpace> {
    // Vertical [outer, inner] offsets from the pinned Chromium focus fixture.
    let (before, after, modifiers) = match operation {
        "space-nested-bottom" => ([170., 258.], [308., 258.], ModifiersState::empty()),
        "space-nested-top" => ([200., 0.], [62., 0.], ModifiersState::SHIFT),
        "space-nested-room-down" => ([170., 26.], [170., 115.], ModifiersState::empty()),
        "space-nested-room-up" => ([170., 220.], [170., 131.], ModifiersState::SHIFT),
        "space-nested-control" => ([170., 258.], [170., 258.], ModifiersState::CONTROL),
        _ => return None,
    };
    Some(NestedSpace {
        before,
        after,
        modifiers,
    })
}

pub(super) async fn capture_nested_space(
    ui: UiAutomation,
    operation: &str,
    case: NestedSpace,
) -> anyhow::Result<()> {
    fn positions(frame: &AutomationSnapshot) -> anyhow::Result<[f32; 2]> {
        Ok([
            get_offset(frame, false)?[1],
            offset(
                node(frame, "inner")?.bounds,
                node(frame, "inner-body")?.bounds,
                false,
            )[1],
        ])
    }

    ui.wait_for_id("setup").visible().await?;
    ui.find_by_id("setup").await?.click().await?;
    ui.find_by_id("inner")
        .await?
        .focus_with_visibility(false)
        .await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let before = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        node(&before, "inner")?.focused,
        "Inner viewport did not receive focus"
    );
    anyhow::ensure!(
        positions(&before)? == case.before,
        "{operation} started at {:?}",
        positions(&before)?
    );

    ui.set_modifiers(case.modifiers).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let after = ui.semantics_snapshot().await?;
    let actual = positions(&after)?;
    anyhow::ensure!(node(&after, "inner")?.focused, "{operation} moved focus");
    anyhow::ensure!(
        actual == case.after,
        "{operation} scrolled to {actual:?}, expected {:?}",
        case.after
    );
    println!("{operation}: {:?} -> {actual:?}", case.before);
    Ok(())
}

fn get_offset(frame: &AutomationSnapshot, rtl: bool) -> anyhow::Result<[f32; 2]> {
    Ok(offset(
        node(frame, "outer")?.bounds,
        node(frame, "outer-body")?.bounds,
        rtl,
    ))
}

pub(super) async fn capture(
    ui: UiAutomation,
    style: &str,
    mode: &str,
    operation: &str,
    rtl: bool,
) -> anyhow::Result<()> {
    let (key, following, modifiers, expected) = match operation {
        "arrow" | "child" => (
            NamedKey::ArrowDown,
            None,
            ModifiersState::empty(),
            [50., 140.],
        ),
        "page" | "child-page" => (
            NamedKey::PageDown,
            None,
            ModifiersState::empty(),
            [50., 238.],
        ),
        "home" | "child-ctrl-home" => (NamedKey::Home, None, ModifiersState::CONTROL, [50., 0.]),
        "child-ctrl-end" => (NamedKey::End, None, ModifiersState::CONTROL, [50., 362.]),
        "end" => (NamedKey::End, None, ModifiersState::empty(), [50., 362.]),
        "space" => (NamedKey::Space, None, ModifiersState::SHIFT, [50., 0.]),
        "horizontal" => (
            NamedKey::ArrowLeft,
            None,
            ModifiersState::empty(),
            [-90., 100.],
        ),
        "same" => (
            NamedKey::ArrowDown,
            Some(NamedKey::ArrowDown),
            ModifiersState::empty(),
            [50., 180.],
        ),
        "reverse" => (
            NamedKey::ArrowDown,
            Some(NamedKey::ArrowUp),
            ModifiersState::empty(),
            [50., 100.],
        ),
        "axis" => (
            NamedKey::ArrowDown,
            Some(NamedKey::ArrowRight),
            ModifiersState::empty(),
            [90., 140.],
        ),
        "shift-arrow" | "child-shift-arrow" => (
            NamedKey::ArrowDown,
            None,
            ModifiersState::SHIFT,
            [50., 100.],
        ),
        "ctrl-arrow" | "child-ctrl-arrow" => (
            NamedKey::ArrowDown,
            None,
            ModifiersState::CONTROL,
            [50., 100.],
        ),
        "child-space" | "child-space-repeat" => {
            (NamedKey::Space, None, ModifiersState::empty(), [50., 100.])
        }
        "child-shift-space" => (NamedKey::Space, None, ModifiersState::SHIFT, [50., 100.]),
        "child-enter" => (NamedKey::Enter, None, ModifiersState::empty(), [50., 100.]),
        "child-shift-left" => (
            NamedKey::ArrowLeft,
            None,
            ModifiersState::SHIFT,
            [-50., 100.],
        ),
        "child-shift-page" => (NamedKey::PageDown, None, ModifiersState::SHIFT, [50., 100.]),
        "child-ctrl-shift-home" => (
            NamedKey::Home,
            None,
            ModifiersState::CONTROL | ModifiersState::SHIFT,
            [50., 100.],
        ),
        _ => anyhow::bail!("Unknown keyboard operation {operation}"),
    };
    ui.wait_for_id("setup").visible().await?;
    ui.find_by_id("setup").await?.click().await?;
    let focus = if operation.starts_with("child") {
        "target"
    } else {
        "outer"
    };
    ui.find_by_id(focus)
        .await?
        .focus_with_visibility(false)
        .await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let start = Instant::now();
    let initial = get_offset(&ui.semantics_snapshot().await?, rtl)?;
    assert_eq!(initial, [if rtl { -50. } else { 50. }, 100.]);
    ui.set_modifiers(modifiers).await?;
    let input = Key::Named(key);
    if operation == "child-space-repeat" {
        for repeat in [false, true, true] {
            ui.key(KeyInput::pressed(input.clone()).repeat(repeat))
                .await?;
        }
        ui.key(KeyInput::released(input)).await?;
    } else {
        ui.press_key(input).await?;
    }
    ui.set_modifiers(ModifiersState::empty()).await?;
    let mut samples = vec![(0, initial)];
    let mut retarget = None;
    // Snapshot commands wait for a committed frame, including presentation transforms.
    while start.elapsed() < Duration::from_millis(315) {
        let actual = get_offset(&ui.semantics_snapshot().await?, rtl)?;
        let elapsed = start.elapsed().as_millis();
        if samples.last().unwrap().1 != actual {
            samples.push((elapsed, actual));
        }
        if let Some(key) = following.filter(|_| elapsed >= 55 && retarget.is_none()) {
            retarget = Some((elapsed, actual));
            ui.press_key(Key::Named(key)).await?;
        }
    }
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let settled = get_offset(&snapshot, rtl)?;
    let focus_held = node(&snapshot, focus)?.focused;
    let Some(AutomationValue::Text(count)) = &node(&snapshot, "setup")?.value else {
        anyhow::bail!("The setup control did not publish the activation counter");
    };
    let activations = count.parse::<usize>()?;
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-keyboard-{operation}");
    let frame = format!("{prefix}.png");
    ui.screenshot_full().await?.save(&frame)?;
    let receipt = json!({"style":style,"mode":mode,"operation":operation,"initial":initial,"settled":settled,"samples":samples,"retarget":retarget,"frame":frame,"focus_held":focus_held,"activations":activations});
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&receipt)?,
    )?;
    anyhow::ensure!(focus_held, "{operation} moved focus");
    let expected_activations = usize::from(matches!(
        operation,
        "child-space" | "child-space-repeat" | "child-shift-space" | "child-enter"
    ));
    anyhow::ensure!(
        activations == expected_activations,
        "{operation} activated {activations} times"
    );
    anyhow::ensure!(
        settled == expected,
        "Unexpected settled offset in {operation}: {settled:?}"
    );
    if expected == initial && following.is_none() {
        anyhow::ensure!(
            samples.len() == 1,
            "{operation} incorrectly scrolled: {samples:?}"
        );
    } else {
        anyhow::ensure!(
            samples.len() >= 4,
            "Keyboard scroll skipped intermediate offsets in {operation}: {samples:?}"
        );
    }
    if let Some((_, before)) = retarget {
        anyhow::ensure!(
            before[1] > initial[1] && before[1] < initial[1] + 40.,
            "Retarget did not intersect the first keyboard scroll: {before:?}"
        );
        if operation == "reverse" {
            anyhow::ensure!(
                samples.iter().any(|(_, sample)| sample[1] > before[1] + 1.),
                "Reversing dropped the original scroll velocity"
            );
        }
    }
    Ok(())
}
