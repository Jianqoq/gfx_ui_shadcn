//! Change authored visibility without remounting or configuring the option.
use gfx_ui_shadcn::gfx_ui::{
    Command, build::BuildContext, ids::ElementId, layout::StyleExt, lib::taffy::Display,
    var::StateCell,
};
use std::{collections::HashMap, rc::Rc};

struct Visibility {
    display: StateCell<Display>,
    visible: StateCell<bool>,
}

#[derive(Clone)]
pub(crate) struct Controls(Rc<HashMap<&'static str, Visibility>>);

impl Controls {
    pub fn register(
        ctx: &mut BuildContext,
        owner: ElementId,
        prefix: &str,
        values: impl IntoIterator<Item = &'static str>,
    ) -> anyhow::Result<Self> {
        let mut targets = HashMap::new();
        for target in values.into_iter().chain(["group"]) {
            let display = StateCell::new(Display::Flex);
            let visible = StateCell::new(true);
            for (operation, show) in [("hide", false), ("show", true)] {
                for property in ["display", "visibility"] {
                    let (display, visible) = (display.clone(), visible.clone());
                    ctx.register_command(
                        owner,
                        &Command::new(
                            format!("{prefix}-{target}.{operation}.{property}"),
                            "Set Select fixture visibility",
                            move |_| {
                                if property == "display" {
                                    display.set(if show { Display::Flex } else { Display::None });
                                } else {
                                    visible.set(show);
                                }
                                Ok(())
                            },
                        ),
                    )?;
                }
            }
            targets.insert(target, Visibility { display, visible });
        }
        Ok(Self(Rc::new(targets)))
    }

    pub fn bind(&self, widget: &mut impl StyleExt, target: &str) {
        let state = &self.0[target];
        widget.display(&state.display).visible(&state.visible);
    }

    pub fn hide(&self, target: &str, property: &str) -> anyhow::Result<()> {
        let state = self
            .0
            .get(target)
            .ok_or_else(|| anyhow::anyhow!("unknown Select visibility target {target}"))?;
        match property {
            "display" => state.display.set(Display::None),
            "visibility" => state.visible.set(false),
            _ => anyhow::bail!("unknown Select visibility property {property}"),
        }
        Ok(())
    }
}
