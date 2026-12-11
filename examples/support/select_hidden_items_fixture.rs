//! Change authored visibility without remounting or configuring the option.
use gfx_ui_shadcn::gfx_ui::{
    Command,
    build::BuildContext,
    ids::ElementId,
    layout::{PaintVisibility, StyleExt},
    lib::taffy::Display,
    var::StateCell,
};
use std::{collections::HashMap, rc::Rc};

struct Visibility {
    display: StateCell<Display>,
    visible: StateCell<bool>,
    paint: StateCell<PaintVisibility>,
}

impl Visibility {
    fn set(&self, property: &str, show: bool) -> anyhow::Result<()> {
        match property {
            "display" => self
                .display
                .set(if show { Display::Flex } else { Display::None }),
            "native" => self.visible.set(show),
            "visibility" => self.paint.set(if show {
                PaintVisibility::Inherit
            } else {
                PaintVisibility::Hidden
            }),
            _ => anyhow::bail!("unknown Select visibility property {property}"),
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(crate) struct Controls(Rc<HashMap<&'static str, Rc<Visibility>>>);

impl Controls {
    pub fn register(
        ctx: &mut BuildContext,
        owner: ElementId,
        prefix: &str,
        values: impl IntoIterator<Item = &'static str>,
    ) -> anyhow::Result<Self> {
        let mut targets = HashMap::new();
        for target in values.into_iter().chain(["group"]) {
            let state = Rc::new(Visibility {
                display: StateCell::new(Display::Flex),
                visible: StateCell::new(true),
                paint: StateCell::new(PaintVisibility::Inherit),
            });
            for (operation, show) in [("hide", false), ("show", true)] {
                for property in ["display", "visibility"] {
                    let state = state.clone();
                    ctx.register_command(
                        owner,
                        &Command::new(
                            format!("{prefix}-{target}.{operation}.{property}"),
                            "Set Select fixture visibility",
                            move |_| state.set(property, show),
                        ),
                    )?;
                }
            }
            targets.insert(target, state);
        }
        Ok(Self(Rc::new(targets)))
    }

    pub fn bind(&self, widget: &mut impl StyleExt, target: &str) {
        let state = &self.0[target];
        widget
            .display(&state.display)
            .visible(&state.visible)
            .paint_visibility(&state.paint);
    }

    pub fn hide(&self, target: &str, property: &str) -> anyhow::Result<()> {
        let state = self
            .0
            .get(target)
            .ok_or_else(|| anyhow::anyhow!("unknown Select visibility target {target}"))?;
        state.set(property, false)
    }
}
