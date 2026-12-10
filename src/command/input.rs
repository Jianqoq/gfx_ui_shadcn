//! cmdk delegates text editing to one real editor. The command only handles navigation keys.
use super::{CommandContext, CommandSelectHandler, model::Kind};
use crate::{
    bindings::Bindings,
    input::{InputEvents, InputProps, InputState},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonEvents, InputGroupAddonProps, InputGroupInput,
    },
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    owner::Owner,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{Rect, Svg},
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::{SemanticPopup, SemanticRole},
    text::{TextAlign, TextAlignDirection, TextStyle},
};

const SEARCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg>"#;

#[derive(Clone, Default)]
pub struct CommandInputEvents {
    /// The callback must update CommandState.search to accept controlled input.
    pub controlled: bool,
    pub on_value_change: Option<CommandSelectHandler>,
}

#[component(hierarchy:root {background {group {editor addon {icon}}}},initialize:initialize,prepare:prepare)]
pub struct CommandInput {
    #[child]
    pub root: Rect,
    #[child]
    pub background: Rect,
    #[child]
    pub group: InputGroup,
    #[child]
    pub editor: InputGroupInput,
    #[child]
    pub addon: InputGroupAddon,
    #[child]
    pub icon: Svg,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    source: Option<crate::data::Provider>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl CommandInput {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "Command Input")?);
        self.source = Some(crate::data::Provider::new(ctx, self.editor.root.as_ref())?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        command: &CommandContext,
        props: InputProps<'_>,
        events: CommandInputEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_with_state(ctx, theme, command, &InputState::default(), props, events)
    }

    /// Reuse normal Input disabled, read-only and invalid behavior; the query is owned by CommandState.
    pub fn configure_with_state(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        command: &CommandContext,
        input: &InputState,
        props: InputProps<'_>,
        events: CommandInputEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = command.model()?;
        m.validate(ctx)?;
        let search = m.config()?.state.search;
        self.bindings.clear();
        let flow = self.direction.as_ref().unwrap().flow(&self.bindings);
        self.root
            .width(pct(100.))
            .pad(px(4.))
            .pad_bottom(px(0.))
            .flex_shrink(0.);
        // CSS paints the background beneath the border. Retain two paint surfaces so
        // equal translucent brushes cannot collapse the two layers into one rounded shape.
        let tokens = theme.tokens.clone();
        self.background.width(pct(100.)).color(
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(alpha(tokens.get_val().input, 0.3))
            }),
        );
        let tokens = theme.tokens.clone();
        self.background
            .border_radius(&self.bindings.cell([tokens.dependency()], move || {
                BorderRadius::all(tokens.get_val().radius)
            }));
        self.group.configure_command(ctx, theme)?;
        self.group.layout_direction(&flow);
        self.addon.configure(
            ctx,
            theme,
            InputGroupAddonProps::default(),
            InputGroupAddonEvents::default(),
        )?;
        self.addon.root.pad_left(px(8.));
        self.icon.data(SEARCH)?;
        self.icon.width(px(16.)).height(px(16.)).flex_shrink(0.);
        let tokens = theme.tokens.clone();
        self.icon
            .current_color(&self.bindings.cell([tokens.dependency()], move || {
                crate::theme::alpha(tokens.get_val().muted_foreground, 0.5)
            }));
        self.icon.exclude_from_semantics();
        let key = command.clone();
        let command_search = search.clone();
        // Native Input validates its accessible name when it is configured.
        let inherited_name = m.0.label.get_ref().clone();
        let accessible_name = if props.accessible_name.trim().is_empty() {
            if inherited_name.trim().is_empty() {
                "Search commands"
            } else {
                &inherited_name
            }
        } else {
            props.accessible_name
        };
        self.editor.root.root.command_input = true;
        self.editor.configure(
            ctx,
            theme,
            &InputState {
                value: search,
                ..input.clone()
            },
            InputProps {
                accessible_name,
                ..props
            },
            InputEvents {
                on_change: Some(std::rc::Rc::new(move |event| {
                    if let Some(change) = &events.on_value_change {
                        change(event.value)?;
                    }
                    if events.controlled && command_search.get_ref().as_str() != event.value {
                        event.cancel();
                    }
                    Ok(())
                })),
                on_key_down: Some(std::rc::Rc::new(move |ctx, e| {
                    let Ok(m) = key.model() else { return Ok(false) };
                    m.key(ctx, e.key, e.modifiers, e.composing)
                })),
                ..Default::default()
            },
        )?;
        let root = &mut self.editor.root.root;
        // The physical input padding comes from InputGroup. Keep RTL queries at the
        // right, including when the text extends into the editor's negative scroll range.
        let inline = flow.clone();
        root.text
            .margin_left(&self.bindings.cell(
                [inline.dependency()],
                move || match inline.get_val() {
                    LayoutDirection::Ltr => LengthPercentageAuto::length(0.),
                    LayoutDirection::Rtl => LengthPercentageAuto::auto(),
                },
            ));
        ctx.provide_default_text_style(
            root.id(),
            self.bindings.value([flow.dependency()], move || TextStyle {
                align: Some(TextAlign::Start),
                align_direction: Some(match flow.get_val() {
                    LayoutDirection::Ltr => TextAlignDirection::Ltr,
                    LayoutDirection::Rtl => TextAlignDirection::Rtl,
                }),
                ..Default::default()
            }),
        )?;
        self.source
            .as_ref()
            .unwrap()
            .set_source_expanded(Some(true));
        root.semantic_role(SemanticRole::EditableComboBox)
            .semantic_expanded(true)
            .semantic_has_popup(SemanticPopup::ListBox)
            .semantic_controls(m.controls())
            .semantic_active_descendant(m.active_descendant());
        if props.accessible_name.trim().is_empty() {
            let label = m.0.label.clone();
            root.accessible_name(&self.bindings.value([label.dependency()], move || {
                let label = label.get_ref();
                if label.trim().is_empty() {
                    "Search commands".to_owned()
                } else {
                    label.clone()
                }
            }));
        }
        m.register(ctx, root.as_mut(), Kind::Input, &self.bindings)?;
        let c = command.clone();
        let id = root.id();
        root.on_mounted(ctx, move |e| {
            super::dialog::AutoFocus::input_mounted(&c, e, id);
            Ok(())
        });
        Ok(())
    }
}
