use super::super::{
    model::BREAKPOINT,
    structure::{Branch, Kind, Part},
};
use crate::{button::ButtonEvents, interaction::Control, label::LabelLink, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument},
    interaction::{PointerEvents, PointerObserver},
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    var::StateCell,
};

#[derive(Clone, Copy, Default)]
pub struct SidebarActionProps<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub expanded: Option<&'a StateCell<bool>>,
    /// Desktop menu actions remain focusable and show on row hover or focus within.
    pub show_on_hover: bool,
}

macro_rules! accessory {
    ($name:ident,$kind:ident,$slot:literal,$group:literal) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name {
            #[child]
            root: Accessory,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.root.attach(ctx, Kind::$kind, $slot)
            }
            pub fn configure(
                self: &mut Box<Self>,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: SidebarActionProps<'_>,
                events: ButtonEvents,
            ) -> gfx_ui::errors::Result<()> {
                self.root.configure(ctx, theme, props, events, $group)
            }
        }
    };
}
accessory!(SidebarGroupAction, Part, "sidebar-group-action", true);
accessory!(SidebarMenuAction, MenuAction, "sidebar-menu-action", false);

#[component(hierarchy:root {target icon},prepare:prepare)]
struct Accessory {
    #[child]
    #[opacity]
    root: Rect,
    #[child]
    target: Rect,
    #[child]
    icon: Svg,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
    #[default(None)]
    observer: Option<PointerObserver>,
    #[default(StateCell::new(false))]
    hovered: StateCell<bool>,
    #[default(StateCell::new(false))]
    focused: StateCell<bool>,
    #[default(StateCell::new(false))]
    narrow: StateCell<bool>,
    #[default(false)]
    hover_reveal: bool,
    #[default(Control::default())]
    control: Control,
}
impl Accessory {
    fn attach(
        &mut self,
        ctx: &mut BuildContext,
        kind: Kind,
        slot: &'static str,
    ) -> gfx_ui::errors::Result<()> {
        let part = Part::new(ctx, self.root.as_ref(), kind, slot)?;
        part.set_source_element(crate::data::SourceElement::Button);
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        if kind == Kind::MenuAction {
            let (hovered, facts) = (self.hovered.clone(), part.facts());
            self.observer = Some(ctx.pointer_observer(self.id(), move |event| {
                hovered.set_if_changed(facts.get_val().row.is_some_and(|id| event.is_within(id)));
                Ok(())
            })?);
        }
        self.part = Some(part);
        self.root
            .position(absolute())
            .width(px(20.0))
            .height(px(20.0))
            .justify_content(justify_center())
            .align_items(align_center())
            .semantic_role(SemanticRole::Button);
        self.target
            .position(absolute())
            .inset_top(px(-8.0))
            .inset_bottom(px(-8.0))
            .inset_left(px(-8.0))
            .inset_right(px(-8.0))
            .color(Color::TRANSPARENT)
            .exclude_from_semantics();
        self.icon
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .exclude_from_semantics();
        self.icon.set_pointer_events(PointerEvents::None);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)?;
        let part = self.part.as_ref().unwrap();
        part.prepare(ctx)?;
        let facts = part.facts().get_val();
        let narrow = facts.panel.is_some_and(|p| p.branch == Branch::Mobile)
            || ctx.viewport_size().is_some_and(|size| size.0 < BREAKPOINT);
        self.narrow.set_if_changed(narrow);
        let watch = self.hover_reveal && !narrow && !facts.icon();
        if let Some(observer) = &self.observer {
            observer.set_enabled(watch);
        }
        if watch {
            self.focused
                .set_if_changed(facts.row.zip(ctx.focused_element()).is_some_and(
                    |(row, focused)| {
                        ctx.tree
                            .node(focused)
                            .is_ok_and(|n| n.ancestors().any(|n| n.id() == row))
                    },
                ));
        } else {
            self.focused.set_if_changed(false);
            self.hovered.set_if_changed(false);
        }
        Ok(())
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: SidebarActionProps<'_>,
        events: ButtonEvents,
        group: bool,
    ) -> gfx_ui::errors::Result<()> {
        let svg = props
            .icon
            .map(|svg| SvgDocument::parse(svg, theme.tokens.get_val().sidebar_foreground))
            .transpose()?;
        let part = self.part.as_ref().unwrap();
        let availability = self.availability.as_ref().unwrap();
        availability.validate(ctx)?;
        let b = part.bindings();
        b.clear();
        self.root.drop_events(ctx)?;
        self.hover_reveal = !group && props.show_on_hover;
        let own_disabled = props.disabled.cloned().unwrap_or_default();
        let disabled = availability.bind_control_disabled(b, &own_disabled);
        let expanded = props.expanded.cloned().unwrap_or_default();
        part.bind_source_expanded(props.expanded);
        self.control.install(self.root.as_mut(), ctx, b, &disabled);
        self.root.semantic_disabled(&disabled);
        let authored_name = !props.label.trim().is_empty();
        LabelLink::use_native_reference(ctx, self.root.as_mut(), true, authored_name)?;
        let semantics = self.root.semantics_handle();
        if authored_name {
            semantics.set_name(props.label);
        } else {
            semantics.clear_name();
        }
        if let Some(expanded) = props.expanded {
            semantics.set_expanded(expanded);
        } else {
            semantics.clear_expanded();
        }
        let control = self.root.interaction_handle();
        control.set_focus_target(true);
        control.set_tab_stop(true);
        control.set_activation_target(true);
        self.root.on_activated(ctx, move |e| {
            if let Some(action) = &events.on_activate {
                action(e)?;
            }
            Ok(())
        });
        let f = part.facts();
        let t = theme.tokens.clone();
        self.root
            .border_radius(&b.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius * 0.8)
            }))
            .inset_right(px(if group { 12.0 } else { 4.0 }));
        let facts = f.clone();
        self.root.inset_top(&b.cell([facts.dependency()], move || {
            LengthPercentageAuto::length(if group {
                14.0
            } else {
                facts.get_val().peer.size.accessory_top()
            })
        }));
        let facts = f.clone();
        self.root
            .visible(&b.cell([facts.dependency()], move || !facts.get_val().icon()));
        self.target.visible(&self.narrow);
        let (hovered, focused, narrow, d, e) = (
            self.hovered.clone(),
            self.focused.clone(),
            self.narrow.clone(),
            disabled.clone(),
            expanded.clone(),
        );
        let reveal = self.hover_reveal;
        self.root.opacity(&b.cell(
            [
                hovered.dependency(),
                focused.dependency(),
                narrow.dependency(),
                d.dependency(),
                e.dependency(),
            ],
            move || {
                if reveal
                    && !(narrow.get_val() || hovered.get_val() || focused.get_val() || e.get_val())
                {
                    0.0
                } else if d.get_val() {
                    0.5
                } else {
                    1.0
                }
            },
        ));
        self.icon.visible(svg.is_some());
        if let Some(svg) = svg {
            self.icon.document(svg);
        }
        let (t, c) = (theme.tokens.clone(), self.control.state.clone());
        self.root
            .color(b.value([t.dependency(), c.dependency()], move || {
                Brush::Solid(if c.get_val().hovered {
                    t.get_val().sidebar_accent
                } else {
                    Color::TRANSPARENT
                })
            }));
        let (t, c) = (theme.tokens.clone(), self.control.state.clone());
        self.icon.current_color(&b.cell(
            [t.dependency(), c.dependency(), f.dependency()],
            move || {
                let (t, peer) = (t.get_val(), f.get_val().peer);
                if c.get_val().hovered || (!group && (peer.hovered || (reveal && peer.active))) {
                    t.sidebar_accent_foreground
                } else {
                    t.sidebar_foreground
                }
            },
        ));
        let (t, c) = (theme.tokens.clone(), self.control.state.clone());
        self.root.ring(
            2.0,
            b.value([t.dependency(), c.dependency()], move || {
                Brush::Solid(if c.get_val().focused {
                    t.get_val().sidebar_ring
                } else {
                    Color::TRANSPARENT
                })
            }),
        );
        Ok(())
    }
}
