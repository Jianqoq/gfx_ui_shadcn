//! Destination and native default action supplied by a composed anchor.
use gfx_ui::{interaction::component_event::Activated, scene::event_ctx::EventCtx};
use std::rc::Rc;

type Navigate = dyn Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()>;

/// Destination and native default action for an authored anchor root.
pub struct AuthoredLink<'a> {
    pub(crate) href: &'a str,
    pub(crate) navigate: Rc<Navigate>,
}

impl<'a> AuthoredLink<'a> {
    pub fn new(
        href: &'a str,
        navigate: impl Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            href,
            navigate: Rc::new(navigate),
        }
    }
}
