//! Resolve source selectors from the mounted logical tree, including through portals.
use super::{SidebarCollapsible, SidebarMenuButtonSize, SidebarSide, SidebarVariant};
use crate::{
    bindings::Bindings,
    data::{self, Attributes},
    part_index::{self, Entries},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    var::{State, StateCell},
};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Branch {
    #[default]
    Desktop,
    Inline,
    Mobile,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PanelState {
    pub branch: Branch,
    pub side: SidebarSide,
    pub variant: SidebarVariant,
    pub collapsible: SidebarCollapsible,
    pub open: bool,
}
impl PanelState {
    pub fn icon(self) -> bool {
        self.branch == Branch::Desktop && !self.open && self.collapsible == SidebarCollapsible::Icon
    }
    pub fn offcanvas(self) -> bool {
        self.branch == Branch::Desktop
            && !self.open
            && self.collapsible == SidebarCollapsible::Offcanvas
    }
    pub fn inset(self) -> bool {
        self.branch == Branch::Desktop && self.variant == SidebarVariant::Inset
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct ButtonState {
    pub size: SidebarMenuButtonSize,
    pub hovered: bool,
    pub active: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Scope {
    Panel(PanelState),
    Button(ButtonState),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Provider,
    Panel,
    Inset,
    MenuItem,
    MenuButton,
    MenuAction,
    MenuBadge,
    Part,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub panel: Option<PanelState>,
    pub inset: bool,
    pub inset_collapsed: bool,
    pub row: Option<ElementId>,
    pub peer: ButtonState,
    pub has_action: bool,
}
impl Facts {
    pub fn icon(self) -> bool {
        self.panel.is_some_and(PanelState::icon)
    }
}

pub(super) struct Family;
impl part_index::Family for Family {
    const NAME: &'static str = "Sidebar";
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Facts;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        _: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut result = HashMap::<ElementId, Facts>::with_capacity(live.len());
        for (&id, entry) in live {
            let node = ctx.tree.node(id)?;
            let mut facts = result.get(&id).copied().unwrap_or_default();
            match entry.kind {
                Kind::Panel => {
                    if matches!(entry.scope.get(), Some(Scope::Panel(panel)) if panel.inset()) {
                        for provider in node
                            .ancestors()
                            .skip(1)
                            .filter_map(|n| live.get(&n.id()).filter(|p| p.kind == Kind::Provider))
                        {
                            result.entry(provider.id).or_default().inset = true;
                        }
                    }
                }
                Kind::Provider => (),
                Kind::Inset => {
                    if let Some(parent) = node.parent() {
                        for panel in parent
                            .child_ids()
                            .take_while(|child| *child != id)
                            .filter_map(|child| match live.get(&child)?.scope.get()? {
                                Scope::Panel(panel) if panel.inset() => Some(panel),
                                _ => None,
                            })
                        {
                            facts.inset = true;
                            facts.inset_collapsed |= !panel.open;
                        }
                    }
                }
                _ => {
                    facts.panel = node.ancestors().skip(1).find_map(|n| {
                        match live.get(&n.id())?.scope.get()? {
                            Scope::Panel(panel) => Some(panel),
                            _ => None,
                        }
                    });
                    if let Some(parent) = node.parent()
                        && let Some(row) =
                            live.get(&parent.id()).filter(|e| e.kind == Kind::MenuItem)
                    {
                        match entry.kind {
                            Kind::MenuAction | Kind::MenuBadge => {
                                facts.row = Some(row.id);
                                // CSS peer only sees menu buttons before the accessory.
                                for peer in parent.child_ids().take_while(|child| *child != id) {
                                    if let Some(Scope::Button(button)) =
                                        live.get(&peer).and_then(|p| p.scope.get())
                                    {
                                        facts.peer = button;
                                    }
                                }
                            }
                            Kind::MenuButton => {
                                facts.has_action = parent.child_ids().any(|child| {
                                    live.get(&child)
                                        .is_some_and(|part| part.kind == Kind::MenuAction)
                                });
                            }
                            _ => (),
                        }
                    }
                }
            }
            result.insert(id, facts);
        }
        Ok(result)
    }
}

pub(super) struct Part {
    member: part_index::Part<Family>,
    attributes: data::Provider,
}
impl Part {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: Kind,
        slot: &'static str,
    ) -> gfx_ui::errors::Result<Self> {
        let member = part_index::Part::new(ctx, root, kind)?;
        let attributes = data::Provider::new(ctx, root)?;
        attributes.bind(ctx, &State::new(self::attributes(slot)))?;
        Ok(Self { member, attributes })
    }
    pub fn set_source_element(&self, element: data::SourceElement) {
        self.attributes.set_source_element(Some(element));
    }
    pub fn bind_source_expanded(&self, expanded: Option<&StateCell<bool>>) {
        self.attributes.bind_source_expanded(expanded);
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.member.prepare(ctx)
    }
    pub fn facts(&self) -> StateCell<Facts> {
        self.member.facts()
    }
    pub fn bindings(&self) -> &Bindings {
        &self.member.bindings
    }
    pub fn scope(&self, value: &StateCell<Scope>) {
        self.member.bind_scope_source(value);
    }
    pub fn attributes(&self, ctx: &BuildContext, value: &State<Attributes>) -> anyhow::Result<()> {
        self.attributes.bind(ctx, value)
    }
}

pub(super) fn attributes(slot: &'static str) -> Attributes {
    let a = Attributes::default().with("slot", slot);
    match slot.strip_prefix("sidebar-") {
        Some("wrapper" | "gap" | "container" | "inset" | "inner") | None => a,
        Some(name) => a.with("sidebar", name),
    }
}
