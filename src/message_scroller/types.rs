//! Source defaults, intent modes and native scroll effects. No temporal executor lives here.
use super::geometry::ScrollAlign;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Opening {
    Start,
    #[default]
    End,
    LastAnchor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    FollowingBottom,
    FreeScrolling,
    AnchoredToMessage,
    SettlingJump,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Behavior {
    #[default]
    Auto,
    Instant,
    Smooth,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub auto_scroll: bool,
    pub opening: Opening,
    pub edge_threshold: f64,
    pub previous_item_peek: f64,
    pub scroll_margin: f64,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            auto_scroll: false,
            opening: Opening::End,
            edge_threshold: 8.,
            previous_item_peek: 64.,
            scroll_margin: 0.,
        }
    }
}
impl Options {
    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            [
                self.edge_threshold,
                self.previous_item_peek,
                self.scroll_margin
            ]
            .into_iter()
            .all(f64::is_finite),
            "Message Scroller options must be finite"
        );
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollOptions {
    pub align: ScrollAlign,
    pub behavior: Behavior,
    pub margin: Option<f64>,
}
impl ScrollOptions {
    pub(super) fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.margin.is_none_or(f64::is_finite),
            "Scroll margin must be finite"
        );
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Start,
    End,
    Position(f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollRequest {
    pub target: Target,
    pub behavior: Behavior,
    /// Native Motion owns the source's 180ms autoscrolling flag lifetime. Start/row jumps
    /// do not request that flag; follow-to-end does. No time is sampled in this model.
    pub mark_autoscrolling: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Rejected,
    Queued,
    Scroll(ScrollRequest),
}
impl Command {
    pub fn accepted(self) -> bool {
        self != Self::Rejected
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Content,
    Resize,
}
