//! Compile and execute the sources in an independent Cargo workspace, not this library.
use cargo_gfx_ui_shadcn::registry::Registry;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn cargo() -> std::ffi::OsString {
    env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}
fn installed(root: &Path, arguments: &[&str]) -> Output {
    let binary = Path::new(env!("CARGO_BIN_EXE_cargo-gfx-ui-shadcn"));
    let mut paths = vec![binary.parent().unwrap().to_owned()];
    paths.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
    Command::new(cargo())
        .arg("gfx-ui-shadcn")
        .args(arguments)
        .env("PATH", env::join_paths(paths).unwrap())
        .current_dir(root)
        .output()
        .unwrap()
}
fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
fn build_and_run_consumer(root: &Path, package: &str) {
    // A different target directory avoids recursively waiting on the parent Cargo test lock.
    let target = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"))
        .join("source-consumer-tests");
    success(
        Command::new(cargo())
            .args([
                "rustc",
                "--release",
                "--offline",
                "-p",
                package,
                "--",
                "-D",
                "warnings",
            ])
            .env("CARGO_TARGET_DIR", &target)
            .current_dir(root)
            .output()
            .unwrap(),
    );
    success(
        Command::new(
            target
                .join("release")
                .join(format!("{package}{}", env::consts::EXE_SUFFIX)),
        )
        .output()
        .unwrap(),
    );
}

#[test]
fn licenses_are_available_without_a_consumer_project() {
    let temp = tempfile::tempdir().unwrap();
    let text = success(installed(temp.path(), &["licenses"]));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for path in [
        "cli/THIRD_PARTY_NOTICES.txt",
        "LICENSE",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "assets/OFL-Inter.txt",
        "licenses/chromium-decimal.txt",
        "licenses/rust-dependencies.txt",
    ] {
        let notice = fs::read_to_string(root.join(path)).unwrap();
        assert!(text.contains(&notice), "missing {path}");
    }
    assert!(!temp.path().join("Cargo.toml").exists());
}

#[test]
fn cargo_command_installs_direction_without_any_component_consumers() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let package = "direction-source-consumer";
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver=\"3\"\n[package]\nname=\"direction-source-consumer\"\nversion=\"0.1.0\"\nedition=\"2024\"\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/main.rs"),
        r#"
pub mod widgets;

use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context, var::StateCell};
use widgets::direction::{Direction, DirectionProvider, use_direction};

fn main() {
    with_build_context(|ctx| {
        let mut provider = DirectionProvider::<DirectionProvider<Rect>>::build(ctx).unwrap();
        let outer = StateCell::new(Direction::Rtl);
        let inner = StateCell::new(Direction::Ltr);
        let reading = use_direction(ctx, provider.as_ref()).unwrap();
        provider.configure(ctx, Some(&outer)).unwrap();
        assert_eq!(reading.source().get_val(), Direction::Ltr);
        provider.root.configure(ctx, Some(&inner)).unwrap();
        let generation = ctx.tree.structure_generation();
        inner.set(Direction::Rtl);
        assert_eq!(reading.source().get_val(), Direction::Rtl);
        assert_eq!(provider.id(), provider.root.root.id());
        assert_eq!(ctx.tree.structure_generation(), generation);
        provider.root.configure(ctx, None).unwrap();
        assert_eq!(reading.source().get_val(), Direction::Ltr);
    });
}
"#,
    )
    .unwrap();

    success(installed(root, &["init", "--module", "widgets"]));
    success(installed(root, &["add", "direction"]));
    let namespace = fs::read_to_string(root.join("src/widgets/mod.rs")).unwrap();
    assert!(namespace.contains("pub mod direction;"));
    for consumer in ["radio_group", "slider", "toggle_group"] {
        assert!(
            !root
                .join("src/widgets")
                .join(format!("{consumer}.rs"))
                .exists()
        );
    }
    build_and_run_consumer(root, package);
}

#[test]
fn cargo_command_installs_owned_sources_in_a_workspace_and_the_consumer_compiles_and_runs() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=[\"app\",\"untouched\"]\nresolver=\"3\"\n",
    )
    .unwrap();
    for name in ["app", "untouched"] {
        let dir = root.join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname=\"{name}\"\nversion=\"0.1.0\"\nedition=\"2024\"\n"),
        )
        .unwrap();
        fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
    }
    let app = root.join("app");
    let original = fs::read(app.join("Cargo.toml")).unwrap();
    let untouched = fs::read(root.join("untouched/Cargo.toml")).unwrap();
    success(installed(
        root,
        &["init", "-p", "app", "--module", "widgets", "--dry-run"],
    ));
    assert!(!app.join("src/widgets").exists());
    assert_eq!(fs::read(app.join("Cargo.toml")).unwrap(), original);
    success(installed(
        root,
        &["init", "-p", "app", "--module", "widgets"],
    ));
    success(installed(root, &["add", "-p", "app", "kbd"]));
    assert!(app.join("src/widgets/kbd/skin.rs").is_file());
    assert!(app.join("src/widgets/input_group_context.rs").is_file());
    assert!(!app.join("src/widgets/input_group.rs").exists());
    assert!(!app.join("src/widgets/kbd/tests.rs").exists());
    success(installed(root, &["add", "-p", "app", "switch"]));
    assert!(app.join("src/widgets/switch.rs").is_file());
    assert!(app.join("src/widgets/label/link/relations.rs").is_file());
    assert!(!app.join("src/widgets/label/link/tests.rs").exists());
    success(installed(root, &["add", "-p", "app", "resizable"]));
    assert!(app.join("src/widgets/resizable/model/resize.rs").is_file());
    assert!(
        app.join("src/widgets/assets/MIT-React-Resizable-Panels.txt")
            .is_file()
    );
    assert!(!app.join("src/widgets/dialog.rs").exists());
    success(installed(root, &["add", "-p", "app", "navigation-menu"]));
    assert!(
        app.join("src/widgets/navigation_menu/surface/transition.rs")
            .is_file()
    );
    assert!(app.join("src/widgets/hover_corridor.rs").is_file());
    assert!(!app.join("src/widgets/dialog.rs").exists());
    success(installed(root, &["add", "-p", "app", "calendar"]));
    assert!(app.join("src/widgets/calendar/model/focus.rs").is_file());
    assert!(app.join("src/widgets/native_select/root.rs").is_file());
    assert!(
        app.join("src/widgets/assets/MIT-React-Day-Picker.txt")
            .is_file()
    );
    assert!(!app.join("src/widgets/calendar/tests.rs").exists());
    assert!(!app.join("src/widgets/dialog.rs").exists());
    success(installed(root, &["add", "-p", "app", "carousel"]));
    assert!(app.join("src/widgets/carousel/model/motion.rs").is_file());
    assert!(
        app.join("src/widgets/assets/MIT-Embla-Carousel.txt")
            .is_file()
    );
    assert!(!app.join("src/widgets/carousel/tests.rs").exists());
    success(installed(root, &["add", "-p", "app", "code-block"]));
    assert!(app.join("src/widgets/code_block/content/body.rs").is_file());
    assert!(app.join("src/widgets/scroll_area/bar/thin.rs").is_file());
    assert!(!app.join("src/widgets/code_block/tests.rs").exists());
    success(installed(root, &["add", "-p", "app", "collapsible"]));
    assert!(
        app.join("src/widgets/collapsible/content/model/size.rs")
            .is_file()
    );
    assert!(!app.join("src/widgets/collapsible/tests.rs").exists());
    success(installed(root, &["add", "-p", "app", "trace"]));
    assert!(app.join("src/widgets/trace/title.rs").is_file());
    assert!(app.join("src/widgets/dialog_action.rs").is_file());
    assert!(!app.join("src/widgets/dialog.rs").exists());
    assert!(!app.join("src/widgets/trace/tests.rs").exists());
    success(installed(root, &["add", "-p", "app", "command"]));
    assert!(app.join("src/widgets/command/score.rs").is_file());
    assert!(app.join("src/widgets/assets/MIT-cmdk.txt").is_file());
    assert!(app.join("src/widgets/input_group/group.rs").is_file());
    assert!(app.join("src/widgets/scroll_area/area.rs").is_file());
    assert!(app.join("src/widgets/dialog.rs").is_file());
    success(installed(
        root,
        &["add", "-p", "app", "button", "card", "dialog"],
    ));
    assert!(!app.join("src/widgets/drawer.rs").exists());
    success(installed(root, &["add", "-p", "app", "drawer"]));
    success(installed(root, &["add", "-p", "app", "sidebar"]));
    success(installed(root, &["add", "-p", "app", "questionnaire"]));
    success(installed(root, &["add", "-p", "app", "toast"]));
    success(installed(root, &["add", "-p", "app", "sonner"]));
    success(installed(root, &["add", "-p", "app", "chart"]));
    success(installed(root, &["add", "-p", "app", "checkbox"]));
    assert!(
        app.join("src/widgets/checkbox/group/selection.rs")
            .is_file()
    );
    assert!(app.join("src/widgets/checkable/hit_area.rs").is_file());
    assert!(app.join("src/widgets/chart/content/tooltip.rs").is_file());
    assert!(app.join("src/widgets/chart/layout/cartesian.rs").is_file());
    assert!(
        app.join("src/widgets/chart/plot/tooltip_visibility.rs")
            .is_file()
    );
    assert!(app.join("src/widgets/sonner/row/pose.rs").is_file());
    assert!(!app.join("src/widgets/sonner/model/tests.rs").exists());
    assert!(app.join("src/widgets/toast/row/pose.rs").is_file());
    assert!(!app.join("src/widgets/toast/store/tests.rs").exists());
    assert!(
        app.join("src/widgets/questionnaire/model/keyboard.rs")
            .is_file()
    );
    assert!(
        !app.join("src/widgets/questionnaire/model/tests.rs")
            .exists()
    );
    assert!(app.join("src/widgets/sidebar/panel.rs").is_file());
    assert!(app.join("src/widgets/sidebar/control/menu.rs").is_file());
    assert!(app.join("src/widgets/sheet.rs").is_file());
    assert!(app.join("src/widgets/tooltip.rs").is_file());
    assert!(!app.join("src/widgets/sidebar/tests.rs").exists());
    assert!(app.join("src/widgets/drawer/swipe.rs").is_file());
    assert!(app.join("src/widgets/drawer/content/skin.rs").is_file());
    assert!(app.join("src/widgets/dialog.rs").is_file());
    success(installed(root, &["add", "-p", "app", "message-scroller"]));
    success(installed(root, &["add", "-p", "app", "input-otp"]));
    success(installed(root, &["add", "-p", "app", "input"]));
    assert!(app.join("src/widgets/input/file/view.rs").is_file());
    assert!(!app.join("src/widgets/dropdown_menu/model.rs").exists());
    success(installed(root, &["add", "-p", "app", "context-menu"]));
    assert!(app.join("src/widgets/context_menu/trigger.rs").is_file());
    assert!(app.join("src/widgets/dropdown_menu/model.rs").is_file());
    success(installed(root, &["add", "-p", "app", "dropdown-menu"]));
    success(installed(root, &["add", "-p", "app", "menubar"]));
    assert!(app.join("src/widgets/menubar/trigger.rs").is_file());
    assert!(app.join("src/widgets/input_otp/edit.rs").is_file());
    assert!(app.join("src/widgets/assets/MIT-Input-OTP.txt").is_file());
    assert!(
        app.join("src/widgets/message_scroller/viewport/measure.rs")
            .is_file()
    );
    assert!(
        !app.join("src/widgets/message_scroller/viewport/tests.rs")
            .exists()
    );
    // Incrementally adding every available component also exercises macro-based aliases,
    // anchored popups and shared helper paths under the non-default namespace.
    let registry = Registry::load().unwrap();
    let mut arguments = vec!["add", "-p", "app"];
    arguments.extend(
        registry
            .components()
            .iter()
            .filter(|c| c.native_module.is_some())
            .map(|c| c.name.as_str()),
    );
    success(installed(root, &arguments));
    for asset in [
        "BSD-Chromium-Broken-Image.txt",
        "chromium-broken-image-100.rgba",
        "chromium-broken-image-200.rgba",
    ] {
        assert!(
            app.join("src/widgets/assets").join(asset).is_file(),
            "missing {asset}"
        );
    }
    let repeated = success(installed(root, &arguments));
    assert!(!repeated.lines().any(|line| line.starts_with("write ")));
    assert_eq!(
        fs::read(root.join("untouched/Cargo.toml")).unwrap(),
        untouched
    );
    assert!(!root.join("untouched/src/widgets").exists());
    let manifest = fs::read_to_string(app.join("Cargo.toml")).unwrap();
    assert!(!manifest.contains("gfx_ui_shadcn"));
    assert!(manifest.contains("jiff"));
    fs::write(app.join("src/main.rs"), r#"
pub mod widgets;
use gfx_ui::var::StateCell;
use widgets::{button::{Button, ButtonProps, ButtonEvents, ButtonLayout, ButtonStyle, ButtonSize}, card::{Card, CardProps}, dialog::Dialog, theme::Theme};
use widgets::kbd::{Kbd, KbdGroup, KbdProps};
use widgets::context_menu::{ContextMenu, ContextMenuState, ContextMenuTrigger};
use widgets::calendar::{Calendar, CalendarDate, CalendarMode, CalendarProps, CalendarSelection, CalendarState};
use widgets::command::{Command, CommandInput, CommandItem, CommandItemProps, CommandList, CommandState};
use widgets::menubar::{Menubar, MenubarMenu, MenubarState};
use widgets::navigation_menu::{NavigationMenu, NavigationMenuState};
use widgets::resizable::{PanelLength, ResizableHandle, ResizablePanel, ResizablePanelGroup, ResizablePanelProps};
#[component(hierarchy:group {left divider right})]
struct NativeSplit {
    #[child] group: ResizablePanelGroup,
    #[child] left: ResizablePanel,
    #[child] divider: ResizableHandle,
    #[child] right: ResizablePanel,
}
use gfx_ui::{build::{BuildContext, Widget}, testing::{with_build_context, settled_semantic_snapshot}, macros::component, elements::Rect, layout::StyleExt, prelude::{px, flex_row}};
use widgets::message_scroller::{Behavior, MessageScroller, MessageScrollerButton, MessageScrollerItem, MessageScrollerItemProps, MessageScrollerProvider, MessageScrollerViewport};
use widgets::{form::{Form,FieldProps},input::{FileInput,FileInputProps,FileInputState,Input,InputState,InputProps,InputEvents,InputType},input_otp::{InputOTP,InputOTPProps,InputOTPState}};
#[component(hierarchy:root {form {input otp file}})]
struct NativeForm {
    #[child] root:Rect,
    #[child] form:Form,
    #[child] input:Input,
    #[child] otp:InputOTP,
    #[child] file:FileInput,
}
#[component(hierarchy:root {viewport end})]
struct NativeTranscript {
    #[child] root:MessageScroller,
    #[child] viewport:MessageScrollerViewport,
    #[child] end:MessageScrollerButton,
}
#[component(hierarchy:root {collapsible {trigger {line {title}} panel}})]
struct NativeTrace {
    #[child] root: widgets::trace::Trace,
    #[child] collapsible: widgets::trace::TraceCollapsible,
    #[child] trigger: widgets::trace::TraceCollapsibleTrigger,
    #[child] line: widgets::trace::TraceLine,
    #[child] title: widgets::trace::TraceTitle,
    #[child] panel: widgets::trace::TraceCollapsibleContent,
}
#[component(hierarchy:root {panel})]
struct NativeAccordionParts {
    #[child] root: Rect,
    #[child] panel: widgets::accordion::AccordionContent,
}
fn verify_authored_button_name(ctx: &mut BuildContext, theme: &Theme) {
    use gfx_ui::elements::{DynChildren, Text};
    use widgets::button::{ButtonContent, ButtonProps};

    let mut button = ButtonContent::<DynChildren>::build(ctx).unwrap();
    button.automation_id("installed-authored-button");
    button.content.handle().push_with::<Text, _>(|caption, _| {
        caption.text("Archive selection".to_owned()).automation_id("installed-authored-caption");
        Ok(())
    }).unwrap();
    button.configure(ctx, theme, ButtonProps::default(), ButtonEvents::default()).unwrap();
    let snapshot = settled_semantic_snapshot(button.as_mut(), ctx, (260., 100.)).unwrap();
    let action = snapshot.unique_node_by_automation_id("installed-authored-button").unwrap();
    let label = snapshot.unique_node_by_automation_id("installed-authored-caption").unwrap();
    assert_eq!(label.name.as_deref(), Some("Archive selection"));
    assert_eq!(label.parent, Some(action.id));
}

fn verify_standalone_toggle(ctx: &mut BuildContext, theme: &Theme) {
    use gfx_ui::elements::Text;
    use widgets::toggle::{Toggle, ToggleEvents, ToggleProps, ToggleState};

    let mut widget = Toggle::build(ctx).unwrap();
    let state = ToggleState::default();
    widget.configure_controlled(
        ctx,
        theme,
        &state,
        ToggleProps { custom: true, native_button: false, ..Default::default() },
        ToggleEvents::default(),
    ).unwrap();
    widget.automation_id("installed-toggle");
    widget.content.handle().push_with::<Text, _>(|caption, _| {
        caption.text("Format selection".to_owned()).automation_id("installed-toggle-caption");
        Ok(())
    }).unwrap();
    let initial = settled_semantic_snapshot(widget.as_mut(), ctx, (320., 120.)).unwrap();
    assert_eq!(initial.unique_node_by_automation_id("installed-toggle-caption").unwrap().name.as_deref(), Some("Format selection"));
    assert_eq!(initial.unique_node_by_automation_id("installed-toggle").unwrap().pressed, Some(false));
    state.pressed.set(true);
    let changed = settled_semantic_snapshot(widget.as_mut(), ctx, (320., 120.)).unwrap();
    assert_eq!(changed.unique_node_by_automation_id("installed-toggle").unwrap().pressed, Some(true));
}

fn verify_copied_button_group(ctx: &mut BuildContext, theme: &Theme) {
    use gfx_ui::semantics::{SemanticOrientation, SemanticRole};
    use widgets::button_group::{
        ButtonGroup, ButtonGroupProps, ButtonGroupSeparator, ButtonGroupState,
        ButtonGroupText, ButtonGroupTextProps, Orientation, button_group_variants,
    };

    let mut group = ButtonGroup::build(ctx).unwrap();
    let state = ButtonGroupState::default();
    group.configure(theme, &state, ButtonGroupProps { accessible_name: Some("Archive controls") });
    group.automation_id("installed-group");
    let children = group.handle();
    let skin = theme.clone();
    children.push_with::<ButtonGroupText, _>(move |part, _| {
        part.configure(&skin, ButtonGroupTextProps { text: "Archive", ..Default::default() })?;
        part.automation_id("installed-group-prefix");
        Ok(())
    }).unwrap();
    let skin = theme.clone();
    children.push_with::<ButtonGroupSeparator, _>(move |part, _| {
        part.configure(&skin, Default::default());
        part.automation_id("installed-group-separator");
        Ok(())
    }).unwrap();
    let skin = theme.clone();
    children.push_with::<Button, _>(move |part, ctx| {
        part.configure(ctx, &skin, ButtonProps { label: "Browse", ..Default::default() }, Default::default())?;
        part.automation_id("installed-group-action");
        Ok(())
    }).unwrap();

    let horizontal = settled_semantic_snapshot(group.as_mut(), ctx, (320., 120.)).unwrap();
    let root = horizontal.unique_node_by_automation_id("installed-group").unwrap();
    let prefix = horizontal.unique_node_by_automation_id("installed-group-prefix").unwrap();
    let separator = horizontal.unique_node_by_automation_id("installed-group-separator").unwrap();
    let button = horizontal.unique_node_by_automation_id("installed-group-action").unwrap();
    assert_eq!((root.role, root.name.as_deref()), (SemanticRole::Group, Some("Archive controls")));
    assert_eq!(separator.orientation, Some(SemanticOrientation::Vertical));
    assert!(prefix.bounds.x < separator.bounds.x && separator.bounds.x < button.bounds.x);

    state.orientation.set(Orientation::Vertical);
    let vertical = settled_semantic_snapshot(group.as_mut(), ctx, (320., 120.)).unwrap();
    let updated_prefix = vertical.unique_node_by_automation_id("installed-group-prefix").unwrap();
    let updated_button = vertical.unique_node_by_automation_id("installed-group-action").unwrap();
    assert_eq!((updated_prefix.id, updated_button.id), (prefix.id, button.id));
    assert!(updated_prefix.bounds.y < updated_button.bounds.y);
    let recipe = button_group_variants(Orientation::Vertical, theme.style.get_val(), theme.tokens.get_val());
    let geometry = recipe.member_geometry(Some((0, 3)));
    assert!(geometry.joined && geometry.first && !geometry.last);
}

fn verify_accordion_inner(ctx: &mut BuildContext, theme: &Theme) {
    use widgets::accordion::*;
    let mut root=Accordion::build(ctx).unwrap();
    root.configure(ctx,&AccordionState::new(vec!["entry".into()]),Default::default()).unwrap();
    let mut item=AccordionItem::<NativeAccordionParts>::build(ctx).unwrap();
    item.configure(ctx,theme,&root.context(),AccordionItemProps {value:Some("entry"),..Default::default()},Default::default()).unwrap();
    item.content.root.display(gfx_ui::lib::taffy::Display::Block).width(px(320.));
    item.content.panel.configure_with_inner::<Rect,_>(ctx,theme,&item.context(),Default::default(),|inner,child,_| {
        inner.pad_left(px(12.)).pad_top(px(6.)).pad_bottom(px(4.)).automation_id("installed-inner");
        child.height(px(20.)).automation_id("installed-child");
        Ok(())
    }).unwrap();
    let mut snapshot=None;
    for _ in 0..4 {snapshot=Some(settled_semantic_snapshot(item.as_mut(),ctx,(320.,120.)).unwrap());}
    let snapshot=snapshot.unwrap();
    let inner=snapshot.unique_node_by_automation_id("installed-inner").unwrap().bounds;
    let child=snapshot.unique_node_by_automation_id("installed-child").unwrap().bounds;
    assert_eq!(inner.height,30.);
    assert_eq!(child.x-inner.x,12.);
}
fn verify_trace(ctx: &mut BuildContext, theme: &Theme) {
    let mut trace = NativeTrace::build(ctx).unwrap();
    let state = widgets::collapsible::CollapsibleState::new(true);
    trace.root.configure(ctx, theme).unwrap();
    trace.collapsible.configure(ctx, &state, Default::default()).unwrap();
    let disclosure = trace.collapsible.context();
    trace.trigger.configure(ctx, theme, &disclosure, widgets::collapsible::CollapsibleTriggerProps {
        accessible_name: Some("Read installed source"),
        ..Default::default()
    }).unwrap();
    trace.trigger.automation_id("trace-trigger");
    trace.line.configure(ctx, theme, Default::default()).unwrap();
    trace.title.configure(ctx, theme, "Read installed source".to_owned()).unwrap();
    trace.panel.configure::<Rect, _>(ctx, theme, &disclosure, Default::default(), |detail, _| {
        detail.height(px(34.)).automation_id("trace-detail");
        Ok(())
    }).unwrap();
    // Commit the Panel's typed body through the same dynamic mutation phase as the window.
    let view = (0..8).find_map(|_| {
        let view = settled_semantic_snapshot(trace.as_mut(), ctx, (200., 100.)).unwrap();
        view.unique_node_by_automation_id("trace-detail").is_some().then_some(view)
    }).expect("the installed Trace detail mounted");
    assert_eq!(view.unique_node_by_automation_id("trace-trigger").unwrap().expanded, Some(true));
    assert_eq!(ctx.tree.size(trace.panel.id()).unwrap().1, 46.);
}
fn verify_drawer(ctx: &mut BuildContext) {
    use widgets::drawer::{Drawer, DrawerContent, DrawerEvents, DrawerProps, DrawerSnapPoint, DrawerState};
    let mut drawer = Drawer::<()>::build(ctx).unwrap();
    let theme = Theme::default();
    theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
    let state = DrawerState::new(true);
    let points = [DrawerSnapPoint::Pixels(80.)];
    drawer.configure(ctx, &theme, &state, DrawerProps { snap_points: &points, show_swipe_handle: true, ..Default::default() },
        DrawerEvents::default(), |popup: &mut Box<DrawerContent<Rect>>, _, _| {
            popup.popup_mut().automation_id("installed-drawer");
            Ok(())
        }).unwrap();
    let view = (0..8).find_map(|_| {
        let view = settled_semantic_snapshot(drawer.as_mut(), ctx, (320., 240.)).unwrap();
        view.unique_node_by_automation_id("installed-drawer").is_some().then_some(view)
    }).expect("the installed Drawer mounted");
    let popup = view.unique_node_by_automation_id("installed-drawer").unwrap();
    assert_eq!(popup.role, gfx_ui::semantics::SemanticRole::Dialog);
    // This headless renderer does not dispatch window hooks. Physical dimensions and logical
    // selection still exercise the installed source; native automation verifies visual travel.
    let id = drawer.context().popup_id().unwrap();
    assert_eq!(ctx.tree.size(id).unwrap(), (320., 144.));
    assert_eq!(drawer.context().snap_point().unwrap(), Some(points[0]));
}
fn verify_sidebar(ctx: &mut BuildContext, theme: &Theme) {
    use widgets::sidebar::{Sidebar, SidebarCollapsible, SidebarProps, SidebarProvider, SidebarProviderEvents};
    let mut sidebar = SidebarProvider::<Sidebar<Rect>>::build(ctx).unwrap();
    let theme = Theme { motion: gfx_ui::var::StateCell::new(gfx_ui::motion::MotionPolicy::Instant), ..theme.clone() };
    sidebar.configure(ctx, &theme, Default::default(), SidebarProviderEvents::default()).unwrap();
    let context = sidebar.context();
    sidebar.content.configure(ctx, &theme, &context, SidebarProps {
        collapsible: SidebarCollapsible::Icon, ..Default::default()
    }, |body, _, _| {
        body.automation_id("installed-sidebar");
        Ok(())
    }).unwrap();
    assert!((0..8).any(|_| settled_semantic_snapshot(sidebar.as_mut(), ctx, (960., 540.)).unwrap()
        .unique_node_by_automation_id("installed-sidebar").is_some()));
    context.toggle().unwrap();
    let view = settled_semantic_snapshot(sidebar.as_mut(), ctx, (960., 540.)).unwrap();
    assert!(view.unique_node_by_automation_id("installed-sidebar").is_some());
    assert_eq!(ctx.tree.size(sidebar.content.id()).unwrap().0, 48.);
}
fn verify_chart(ctx: &mut BuildContext, theme: &Theme) {
    use widgets::chart::*;
    let mut chart = ChartContainer::<ChartPlot>::build(ctx).unwrap();
    let config = ChartConfig::from([("amount".into(), ChartSeriesStyle {
        label: Some("Amount".into()), color: Some(ChartToken::One.into()), icon: None,
    })]);
    let style = chart.configure(theme, config).unwrap();
    assert_eq!(style.color("amount"), Some(theme.tokens.get_val().chart_1));
    let spec = ChartSpec::new(ChartKind::Cartesian(CartesianChart::new(
        vec!["Monday".into()],
        vec![CartesianSeries {
            key: "amount".into(), values: vec![Some(5.0)],
            mark: SeriesMark::Bar { radii: [2.0; 4] }, stack: None,
        }],
        ChartAxis::new(0.0, 10.0),
    )));
    let mut options = ChartPlotProps::new(spec);
    options.legend = Some(ChartLegendOptions::default());
    options.accessible_name = "Installed chart".into();
    chart.content.configure(ctx, &style, options).unwrap();
    chart.content.root.automation_id("installed-chart");
    let view = settled_semantic_snapshot(chart.as_mut(), ctx, (520.0, 320.0)).unwrap();
    assert_eq!(view.unique_node_by_automation_id("installed-chart").unwrap().name.as_deref(), Some("Installed chart"));
}
fn verify_checkbox(ctx: &mut BuildContext, theme: &Theme) {
    use widgets::{
        checkable::CheckableState,
        checkbox::{Checkbox, CheckboxProps},
    };
    let mut checkbox = Checkbox::build(ctx).unwrap();
    let state = CheckableState::new(false);
    let indeterminate = gfx_ui::var::StateCell::new(true);
    checkbox.configure(ctx, theme, &state, CheckboxProps {
        accessible_name: "Installed checkbox",
        indeterminate: Some(&indeterminate),
        ..Default::default()
    }, Default::default()).unwrap();
    checkbox.automation_id("installed-checkbox");
    let mixed = settled_semantic_snapshot(checkbox.as_mut(), ctx, (120., 90.)).unwrap();
    let node = mixed.unique_node_by_automation_id("installed-checkbox").unwrap();
    assert_eq!(node.role, gfx_ui::semantics::SemanticRole::Checkbox);
    assert_eq!(node.name.as_deref(), Some("Installed checkbox"));
    assert_eq!(node.indeterminate, Some(true));
    state.checked.set(true);
    indeterminate.set(false);
    let checked = settled_semantic_snapshot(checkbox.as_mut(), ctx, (120., 90.)).unwrap();
    let node = checked.unique_node_by_automation_id("installed-checkbox").unwrap();
    assert_eq!(node.checked, Some(true));
    assert_eq!(node.indeterminate, Some(false));
}
fn verify_sonner(ctx: &mut BuildContext, theme: &Theme) {
    use widgets::sonner::{CloseReason, SonnerKind, SonnerManager, SonnerOptions, Toaster};
    let manager = SonnerManager::new();
    let mut toaster = Toaster::<Rect>::build(ctx).unwrap();
    toaster.configure(ctx, theme, Some(&manager), Default::default()).unwrap();
    let id = manager.success("Ready", SonnerOptions::default());
    assert_eq!(toaster.entries().get_ref()[0].kind, SonnerKind::Success);
    assert!(manager.dismiss(&id));
    assert!(toaster.entries().get_ref().is_empty());
    assert_eq!(manager.get_history()[0].closed, Some(CloseReason::Dismissed));
}

fn verify_toast(ctx: &mut BuildContext) {
    use widgets::toast::{ToastOptions, ToastPhase, ToastProvider, ToastUpdate, use_toast_manager};
    let mut provider = ToastProvider::build(ctx).unwrap();
    provider.configure(ctx, Default::default()).unwrap();
    let context = provider.context();
    let manager = use_toast_manager(&context).unwrap();
    let id = manager.add(ToastOptions::new("Saved"));
    let row = context.entry(&id).unwrap().unwrap();
    manager.update(&id, ToastUpdate::title("Replay saved"));
    assert_eq!(row.snapshot().unwrap().title, "Replay saved");
    manager.close(&id);
    assert_eq!(row.snapshot().unwrap().phase, ToastPhase::Ending);
}
fn verify_questionnaire(ctx: &mut BuildContext, theme: &Theme) {
    use widgets::input::InputType;
    use widgets::questionnaire::{
        Questionnaire, QuestionnaireChoice, QuestionnaireChoiceProps, QuestionnaireInput,
        QuestionnaireInputProps, QuestionnaireItem, QuestionnaireItemProps, QuestionnaireProps,
    };
    let mut questionnaire = Questionnaire::build(ctx).unwrap();
    questionnaire.configure(ctx, theme, QuestionnaireProps {
        native_validation: true, ..Default::default()
    }, Default::default()).unwrap();
    let context = questionnaire.context();
    let skin = theme.clone();
    let address = context.clone();
    let theme = theme.clone();
    let root = context.clone();
    questionnaire.handle().push_with::<QuestionnaireItem, _>(move |item, ctx| {
        item.configure(ctx, &theme, &root, QuestionnaireItemProps {name: "size", ..Default::default()})?;
        let question = item.context()?;
        item.root.handle().push_with::<QuestionnaireChoice, _>(move |choice, ctx| {
            choice.configure(ctx, &theme, &question, QuestionnaireChoiceProps {
                value: "small", label: "Small", default_checked: true, ..Default::default()
            })
        }).map_err(anyhow::Error::new)?;
        Ok(())
    }).unwrap();
    questionnaire.handle().push_with::<QuestionnaireItem, _>(move |item, ctx| {
        item.configure(ctx, &skin, &address, QuestionnaireItemProps {name: "contact", ..Default::default()})?;
        let question = item.context()?;
        item.root.handle().push_with::<QuestionnaireInput, _>(move |input, ctx| {
            input.configure(ctx, &skin, &question, QuestionnaireInputProps {
                accessible_name: "Contact", kind: InputType::Email { multiple: false },
                default_value: " user@example.com ", ..Default::default()
            })
        }).map_err(anyhow::Error::new)?;
        Ok(())
    }).unwrap();
    assert!((0..8).any(|_| {
        settled_semantic_snapshot(questionnaire.as_mut(), ctx, (680., 420.)).unwrap();
        let answers = context.form_data(ctx).unwrap();
        context.snapshot().unwrap().current == 1 && answers.get("size") == Some("small")
            && answers.get("contact") == Some("user@example.com")
    }));
    assert!(context.submit(ctx).unwrap());
}
struct CompactButton(StateCell<f32>);
impl ButtonStyle for CompactButton {
    fn metrics_dependencies(&self) -> Vec<gfx_ui::var::Dependency> {
        vec![self.0.dependency()]
    }
    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        base.height = self.0.get_val();
        base
    }
}
fn verify_transcript(ctx: &mut BuildContext, theme: &Theme) {
    let mut transcript = NativeTranscript::build(ctx).unwrap();
    transcript.root.width(px(200.)).height(px(88.));
    let provider = MessageScrollerProvider::new(ctx, transcript.root.as_ref(), Default::default()).unwrap();
    transcript.root.apply(ctx, &provider).unwrap();
    transcript.viewport.apply(ctx, theme, &provider).unwrap();
    transcript.viewport.inline_direction(gfx_ui::lib::taffy::Direction::Rtl);
    transcript.viewport.content_mut().apply(ctx, &provider).unwrap();
    for name in ["entry", "latest"] {
        let row_provider = provider.clone();
        transcript.viewport.content_mut().root.handle().push_with::<MessageScrollerItem,_>(move |row, ctx| {
            row.apply(ctx, &row_provider, MessageScrollerItemProps { message_id: Some(name.into()), ..Default::default() })?;
            row.root.height(px(96.));
            Ok(())
        }).unwrap();
    }
    transcript.end.configure(ctx, theme, &provider, Default::default(), None).unwrap();
    let visibility = provider.visibility().unwrap();
    settled_semantic_snapshot(transcript.as_mut(), ctx, (200., 88.)).unwrap();
    assert_eq!(transcript.viewport.position(), 104.);
    assert_eq!(visibility.snapshot().unwrap().visible_message_ids, ["latest"]);
    assert!(provider.scrollable().unwrap().start);
    assert!(provider.scroll_to_start(Behavior::Instant).unwrap());
    settled_semantic_snapshot(transcript.as_mut(), ctx, (200., 88.)).unwrap();
    assert_eq!(transcript.viewport.position(), 0.);
    assert_eq!(visibility.snapshot().unwrap().visible_message_ids, ["entry"]);
    assert!(provider.scrollable().unwrap().end);
}
fn verify_palette(ctx: &mut BuildContext, theme: &Theme) {
    let mut root = Command::<gfx_ui::elements::DynChildren>::build(ctx).unwrap();
    let state = CommandState::default();
    root.configure(ctx, theme, &state, Default::default(), Default::default()).unwrap();
    let context = root.context();
    let input_context = context.clone();
    let input_theme = theme.clone();
    root.body_mut().handle().push_with::<CommandInput, _>(move |input, ctx| {
        input.configure(ctx, &input_theme, &input_context, Default::default(), Default::default())?;
        Ok(())
    }).unwrap();
    let list_context = context.clone();
    let list_theme = theme.clone();
    root.body_mut().handle().push_with::<CommandList, _>(move |list, ctx| {
        list.configure(ctx, &list_theme, &list_context, "")?;
        list.body_mut().handle().push_with::<CommandItem, _>(move |item, ctx| {
            item.configure(ctx, &list_theme, &list_context, CommandItemProps {
                keywords: &["installed"], ..CommandItemProps::new("Open source")
            })?;
            Ok(())
        }).unwrap();
        Ok(())
    }).unwrap();
    state.search.set("installed".into());
    let snapshot = settled_semantic_snapshot(root.as_mut(), ctx, (320., 240.)).unwrap();
    assert_eq!(context.value().unwrap().as_deref(), Some("Open source"));
    assert!(snapshot.nodes.iter().any(|node| node.role == gfx_ui::semantics::SemanticRole::EditableComboBox
        && node.expanded == Some(true) && node.active_descendant.is_some()));
}
fn verify_document(ctx: &mut BuildContext, theme: &Theme) {
    let mut root = gfx_ui::elements::DynChildren::build(ctx).unwrap();
    root.width(px(320.)).height(px(80.)).flex_direction(flex_row());
    let document = gfx_ui::elements::TextSelectionDocument::new(ctx, root.as_ref()).unwrap();
    for label in ["One", "Two"] {
        let theme=theme.clone();
        root.handle().push_with::<Button,_>(move |button,ctx| {
            button.configure(ctx,&theme,ButtonProps {label,..Default::default()},ButtonEvents::default())
        }).unwrap();
    }
    settled_semantic_snapshot(root.as_mut(),ctx,(320.,80.)).unwrap();
    document.selection().select_all().unwrap();
    assert_eq!(document.selection().selected_text().as_deref(),Some("One\nTwo"));
    ctx.remove(root.id()).unwrap();
    assert!(!document.is_alive());
}
fn verify_owned_badge(ctx: &mut BuildContext, theme: &Theme) {
    use gfx_ui::semantics::SemanticRole;
    use widgets::badge::{Badge, BadgeProps, BadgeRender, BadgeRenderProps, BadgeVariant, badge_variants};

    let mut badge = Badge::build(ctx).unwrap();
    badge.configure(theme, BadgeProps {
        label: "Owned Badge", variant: BadgeVariant::Outline, ..Default::default()
    }).unwrap();
    badge.label.automation_id("owned-badge-label");
    let snapshot = settled_semantic_snapshot(badge.as_mut(), ctx, (200., 80.)).unwrap();
    let label = snapshot.unique_node_by_automation_id("owned-badge-label").unwrap();
    assert_eq!(label.name.as_deref(), Some("Owned Badge"));
    assert_eq!(label.role, SemanticRole::Label);
    assert!(!label.focusable);
    let mut custom = BadgeRender::<Rect>::build(ctx).unwrap();
    custom.configure(ctx, theme, BadgeRenderProps {
        variant: BadgeVariant::Link, anchor: true, ..Default::default()
    }).unwrap();
    assert_eq!(custom.id(), custom.root.id());
    assert_eq!(badge_variants(BadgeVariant::Link).data_variant(), "link");
}
use widgets::bubble::{Bubble, BubbleContent, BubbleGroup, BubbleReactions};
#[component(hierarchy:group {bubble {content {caption} reactions {reaction_caption}}})]
struct CopiedBubble {
    #[child] group: BubbleGroup,
    #[child] bubble: Bubble,
    #[child] content: BubbleContent,
    #[child] caption: gfx_ui::elements::Text,
    #[child] reactions: BubbleReactions,
    #[child] reaction_caption: gfx_ui::elements::Text,
}
fn verify_owned_bubble(ctx: &mut BuildContext, theme: &Theme) {
    use gfx_ui::semantics::SemanticRole;

    let mut scene = CopiedBubble::build(ctx).unwrap();
    scene.group.configure(ctx).unwrap();
    scene.bubble.configure(ctx, Default::default()).unwrap();
    scene.content.configure(ctx, theme).unwrap();
    scene.reactions.configure(ctx, theme, Default::default()).unwrap();
    scene.caption.text("Saved conversation".to_owned()).automation_id("owned-bubble-text");
    scene.reaction_caption.text("+2".to_owned()).automation_id("owned-bubble-count");
    let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (240., 140.)).unwrap();
    for (id, name) in [("owned-bubble-text", "Saved conversation"), ("owned-bubble-count", "+2")] {
        let text = snapshot.unique_node_by_automation_id(id).unwrap();
        assert_eq!(text.name.as_deref(), Some(name));
        assert_eq!(text.role, SemanticRole::Label);
        assert!(!text.focusable && !text.invokable);
    }
}
fn main() {
    let popup = with_build_context(|ctx| {
        let theme = Theme::default();
        verify_document(ctx, &theme);
        verify_owned_badge(ctx, &theme);
        verify_owned_bubble(ctx, &theme);
        verify_transcript(ctx, &theme);
        verify_palette(ctx, &theme);
        verify_accordion_inner(ctx, &theme);
        verify_standalone_toggle(ctx, &theme);
        verify_authored_button_name(ctx, &theme);
        verify_copied_button_group(ctx, &theme);
        verify_trace(ctx, &theme);
        verify_drawer(ctx);
        verify_sidebar(ctx, &theme);
        verify_questionnaire(ctx, &theme);
        verify_toast(ctx);
        verify_sonner(ctx, &theme);
        verify_chart(ctx, &theme);
        verify_checkbox(ctx, &theme);
        let mut calendar = Calendar::build(ctx).unwrap();
        let date: CalendarDate = "2025-10-20".parse().unwrap();
        let state = CalendarState::new(date);
        calendar.configure(ctx, &theme, &state, CalendarProps { today: Some(date),
            mode: CalendarMode::Single { required: false }, ..Default::default() },
            Default::default()).unwrap();
        // Month, week and day slots each commit their owned children.
        assert!((0..8).any(|_| {
            settled_semantic_snapshot(calendar.as_mut(), ctx, (440., 420.)).unwrap()
                .unique_node_by_automation_id("month-0.day-2025-10-20").is_some()
        }));
        assert!(calendar.context().select_date(date).unwrap());
        assert_eq!(calendar.context().snapshot().unwrap().selected, CalendarSelection::Single(date));
        let mut split = NativeSplit::build(ctx).unwrap();
        split.left.configure(ctx, ResizablePanelProps {
            id: Some("left".into()), default_size: Some(PanelLength::Percent(35.)), ..Default::default()
        }, Default::default()).unwrap();
        split.divider.configure(ctx, &theme, Default::default()).unwrap();
        settled_semantic_snapshot(split.as_mut(), ctx, (500., 250.)).unwrap();
        assert_eq!(split.group.group_ref().get_layout()["left"], 35.);
        split.left.panel_ref().resize(PanelLength::Percent(45.)).unwrap();
        assert_eq!(split.group.group_ref().get_layout()["left"], 45.);
        let mut navigation = NavigationMenu::<u8, Rect>::build(ctx).unwrap();
        navigation.configure(ctx, &theme, &NavigationMenuState::default(), Default::default(), Default::default()).unwrap();
        assert!(navigation.context().select(Some(7)).unwrap());
        assert_eq!(*navigation.context().value().unwrap().get_ref(), Some(7));
        let mut context_menu = ContextMenu::build(ctx).unwrap();
        let state = ContextMenuState::default();
        context_menu.configure::<Rect,_>(ctx, &theme, &state, Default::default(), Default::default(), |_, _, _| Ok(())).unwrap();
        let mut region = ContextMenuTrigger::<Rect>::build(ctx).unwrap();
        region.configure(ctx, &context_menu.context(), Default::default()).unwrap();
        assert!(region.open_at((30.0, 60.0)).unwrap());
        assert!(context_menu.context().is_open());
        let mut bar = Menubar::<Rect>::build(ctx).unwrap();
        bar.configure(ctx, &theme, &MenubarState::default(), Default::default()).unwrap();
        let mut file = MenubarMenu::build(ctx).unwrap();
        file.configure::<Rect,_>(ctx, &theme, &bar.context(), &Default::default(), Default::default(), Default::default(), |_,_,_| Ok(())).unwrap();
        assert!(!bar.context().has_open_menu());
        assert!(file.context().open(None).unwrap());
        assert!(bar.context().has_open_menu());
        let mut button = Button::build(ctx).unwrap();
        let button_height = StateCell::new(26.0);
        button.configure_with_style(ctx, &theme, ButtonProps { label: "Owned source", ..Default::default() }, ButtonEvents::default(), CompactButton(button_height.clone())).unwrap();
        let mut key = Kbd::build(ctx).unwrap();
        key.configure(&theme, KbdProps { label: "K", ..Default::default() }).unwrap();
        let child = key.root.handle().push_with::<gfx_ui::elements::Text,_>(|text,_| {text.text("Alt".to_owned());Ok(())}).unwrap().0;
        settled_semantic_snapshot(key.as_mut(), ctx, (160.,40.)).unwrap();
        assert_eq!(key.id(),key.root.id());
        assert!(key.root.contains(child));
        assert_eq!(key.get_base().get_size().1,20.);
        let mut group = KbdGroup::build(ctx).unwrap();
        group.configure();
        assert!(settled_semantic_snapshot(button.as_mut(), ctx, (200., 88.)).unwrap().nodes.iter().any(|node| node.name.as_deref() == Some("Owned source") && node.bounds.height == 26.0));
        let button_id = button.id();
        button_height.set(40.0);
        assert!(settled_semantic_snapshot(button.as_mut(), ctx, (200., 88.)).unwrap().nodes.iter().any(|node| node.name.as_deref() == Some("Owned source") && node.bounds.height == 40.0));
        assert_eq!(button.id(), button_id);
        let mut card = Card::build(ctx).unwrap();
        card.configure(ctx, &theme, CardProps::default()).unwrap();
        let mut form=NativeForm::build(ctx).unwrap();
        form.input.configure(ctx,&theme,&InputState::new("owned value"),InputProps{accessible_name:"Note",..Default::default()},InputEvents::default()).unwrap();
        let owner=form.form.context();
        owner.bind(ctx,form.input.as_ref(),FieldProps{name:Some("note")}).unwrap();
        assert_eq!(owner.data(ctx).unwrap().get("note"),Some("owned value"));
        let email = InputState::new("invalid email");
        form.input.configure_typed(ctx,&theme,&email,InputProps::default(),InputEvents::default(),InputType::Email{multiple:false}).unwrap();
        assert!(!owner.check_validity(ctx).unwrap());
        email.value.set(" user@example.com ".into());
        assert_eq!(owner.data(ctx).unwrap().get("note"),Some("user@example.com"));
        assert!(owner.check_validity(ctx).unwrap());
        let file = FileInputState::default();
        file.required.set(true);
        form.file.configure(ctx,&theme,&file,FileInputProps{accessible_name:"Picture",..Default::default()},None).unwrap();
        owner.bind(ctx,form.file.as_ref(),FieldProps{name:Some("picture")}).unwrap();
        assert_eq!(owner.data(ctx).unwrap().get("picture"),Some(""));
        assert!(!owner.check_validity(ctx).unwrap());
        let code = InputOTPState::new("123456");
        form.otp.configure(ctx,&theme,&code,InputOTPProps{max_length:6,accessible_name:"Code",..Default::default()},Default::default()).unwrap();
        owner.bind(ctx,form.otp.as_ref(),FieldProps{name:Some("otp")}).unwrap();
        assert_eq!(owner.data(ctx).unwrap().get("otp"),Some("123456"));
        assert_eq!(form.otp.context().slot(5).unwrap().character,Some(u16::from(b'6')));
        let combo = widgets::combobox::Combobox::<String>::build(ctx).unwrap();
        let state = widgets::combobox::ComboboxState::new(Some("Apple".to_owned()));
        combo.configure(ctx, &state, Default::default(), None, Some("en-US")).unwrap();
        assert_eq!(&*combo.context().state().unwrap().input_value.get_ref(), "Apple");
        let mut options=gfx_ui::elements::DynChildren::build(ctx).unwrap();
        let mut values=gfx_ui::elements::DynChildren::build(ctx).unwrap();
        let context=combo.context();
        let _options=widgets::combobox::ComboboxCollection::mount::<gfx_ui::elements::Rect>(ctx,&mut options,&context,|row,_,data| {
            row.semantic_value(&data.value);Ok(())
        }).unwrap();
        let _values=widgets::combobox::ComboboxValue::render::<_,gfx_ui::elements::Rect>(ctx,&mut values,&context,|row,_,data| {
            row.semantic_value(&data.value);Ok(())
        }).unwrap();
        let anchor=widgets::combobox::use_combobox_anchor();anchor.bind(ctx,card.as_mut()).unwrap();
        let mut chips=widgets::combobox::ComboboxChips::<String>::build(ctx).unwrap();
        chips.configure(ctx,&theme,&context).unwrap();
        let mut chip=widgets::combobox::ComboboxChip::<String>::build(ctx).unwrap();
        chip.configure(ctx,&theme,&chips.context(),Default::default()).unwrap();
        chip.content.text("Apple".to_owned());
        assert_ne!(chip.remove_button().id(),chip.id());
        let mut attachment=widgets::attachment::Attachment::build(ctx).unwrap();
        attachment.configure(ctx,&widgets::theme::Theme::default(),widgets::attachment::AttachmentProps::default()).unwrap();
        let mut group=widgets::attachment::AttachmentGroup::build(ctx).unwrap();group.configure(ctx).unwrap();
        let mut media=widgets::attachment::AttachmentMedia::build(ctx).unwrap();
        media.configure(ctx,&theme,widgets::attachment::AttachmentMediaProps {
            variant: widgets::attachment::AttachmentMediaVariant::Image,
            ..Default::default()
        }).unwrap();
        let photo = gfx_ui::var::State::new(widgets::attachment::AttachmentImageSource::Loading);
        let bound = photo.clone();
        media.root.handle().push_with::<widgets::attachment::AttachmentImage,_>(move |image,ctx| {
            image.bind_source(ctx, &bound, Some("Installed thumbnail"))?;
            image.root.automation_id("installed-attachment-image");
            Ok(())
        }).unwrap();
        let pending = gfx_ui::testing::settled_semantic_snapshot(media.as_mut(), ctx, (200.,120.)).unwrap();
        let label = pending.unique_node_by_automation_id("installed-attachment-image").unwrap();
        let image_identity = (label.id, label.bounds);
        let brush = gfx_ui::utils::brush::ImageBrush::from_rgba8(2,1,vec![15,60,210,255,10,160,55,255]).unwrap();
        photo.set(widgets::attachment::AttachmentImageSource::Ready(brush));
        let ready = gfx_ui::testing::settled_semantic_snapshot(media.as_mut(), ctx, (200.,120.)).unwrap();
        let label = ready.unique_node_by_automation_id("installed-attachment-image").unwrap();
        assert_eq!((label.id, label.bounds), image_identity);
        assert_eq!(label.name.as_deref(), Some("Installed thumbnail"));
        let mut content=widgets::attachment::AttachmentContent::build(ctx).unwrap();content.configure(ctx,&widgets::theme::Theme::default()).unwrap();
        let mut title=widgets::attachment::AttachmentTitle::build(ctx).unwrap();title.configure(ctx,&widgets::theme::Theme::default()).unwrap();
        let mut description=widgets::attachment::AttachmentDescription::build(ctx).unwrap();description.configure(ctx,&widgets::theme::Theme::default()).unwrap();
        let mut actions=widgets::attachment::AttachmentActions::build(ctx).unwrap();actions.configure(ctx,&widgets::theme::Theme::default()).unwrap();
        let mut action=widgets::attachment::AttachmentAction::build(ctx).unwrap();
        action.configure(ctx,&widgets::theme::Theme::default(),widgets::attachment::AttachmentActionProps{accessible_name:Some("Remove attachment"),..Default::default()},widgets::button::ButtonEvents::default()).unwrap();
        let mut attachment_trigger=widgets::attachment::AttachmentTrigger::build(ctx).unwrap();
        attachment_trigger.configure(ctx,widgets::attachment::AttachmentTriggerProps{accessible_name:"Open attachment",..Default::default()},widgets::button::ButtonEvents::default()).unwrap();
        let mut message=widgets::message::Message::build(ctx).unwrap();
        message.configure(ctx,&theme,widgets::message::MessageProps::default()).unwrap();
        let mut message_group=widgets::message::MessageGroup::build(ctx).unwrap();message_group.configure(ctx,&theme).unwrap();
        let mut message_avatar=widgets::message::MessageAvatar::build(ctx).unwrap();message_avatar.configure(ctx,&theme).unwrap();
        let mut message_content=widgets::message::MessageContent::build(ctx).unwrap();message_content.configure(ctx,&theme).unwrap();
        let mut message_header=widgets::message::MessageHeader::build(ctx).unwrap();message_header.configure(ctx,&theme).unwrap();
        let mut message_footer=widgets::message::MessageFooter::build(ctx).unwrap();message_footer.configure(ctx,&theme).unwrap();
        let mut trigger=widgets::combobox::ComboboxTrigger::<String>::build(ctx).unwrap();
        trigger.configure_value(ctx,&theme,&context,Default::default(),"Choose fruit").unwrap();
        assert_ne!(trigger.id(),chips.id());
        let mut bare=widgets::combobox::ComboboxChipsInput::<String>::build(ctx).unwrap();
        bare.configure(ctx,&theme,&context,widgets::input::InputProps {accessible_name:"Fruit",placeholder:""}).unwrap();
        Dialog::<()>::build(ctx).unwrap()
    });
    assert!(popup.context().state().is_err(), "a retained widget cannot retain a destroyed consumer window");
}
"#).unwrap();
    build_and_run_consumer(root, "app");
    let path = app.join("src/widgets/button.rs");
    fs::write(&path, "// owned and changed by the application\n").unwrap();
    let before = fs::read(app.join("Cargo.toml")).unwrap();
    let output = installed(root, &["add", "-p", "app", "dialog"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("locally modified"));
    assert_eq!(fs::read(app.join("Cargo.toml")).unwrap(), before);
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "// owned and changed by the application\n"
    );
}
