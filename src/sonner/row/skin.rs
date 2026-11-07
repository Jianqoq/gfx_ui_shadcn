use super::super::{SonnerKind, ToasterProps, state::Notice};
use crate::theme::{Mode, Tokens, alpha};
use gfx_ui::{
    Color,
    text::{Family, TextWeight},
};

#[cfg(target_os = "windows")]
pub(super) const FAMILY: Family = Family::Name("Segoe UI");
#[cfg(not(target_os = "windows"))]
pub(super) const FAMILY: Family = Family::SansSerif;
#[cfg(target_os = "windows")]
pub(super) const MEDIUM: TextWeight = TextWeight::SEMIBOLD;
#[cfg(not(target_os = "windows"))]
pub(super) const MEDIUM: TextWeight = TextWeight::MEDIUM;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Palette {
    pub background: Color,
    pub border: Color,
    pub foreground: Color,
    pub description: Color,
    pub action: Color,
    pub action_text: Color,
    pub cancel: Color,
    pub close: Color,
    pub close_border: Color,
    pub close_text: Color,
    pub close_hover: Color,
    pub close_hover_border: Color,
    pub radius: f32,
}

impl Palette {
    pub fn resolve(tokens: Tokens, props: &ToasterProps, notice: &Notice) -> Self {
        let options = &notice.options;
        let mode = props.mode.unwrap_or(tokens.mode);
        let dark = mode == Mode::Dark;
        let invert = props.invert || options.invert.unwrap_or_default();
        let (background, border, foreground) = if invert {
            if dark {
                (Color::WHITE, gray(242), gray(23))
            } else {
                (Color::BLACK, gray(51), gray(252))
            }
        } else {
            (tokens.popover, tokens.border, tokens.popover_foreground)
        };
        let colors = options
            .rich_colors
            .unwrap_or(props.rich_colors)
            .then(|| rich(mode, notice.kind))
            .flatten();
        let (row_background, row_border, row_text) =
            colors.unwrap_or((background, border, foreground));
        let (close, close_border, close_text) = colors.unwrap_or_else(|| {
            if dark {
                (background, border, foreground)
            } else {
                (background, gray(237), gray(23))
            }
        });
        let (close_hover, close_hover_border) = if dark {
            (gray(31), gray(64))
        } else {
            (gray(248), gray(232))
        };
        Self {
            background: row_background,
            border: row_border,
            foreground: row_text,
            description: if colors.is_some() {
                row_text
            } else if dark {
                gray(232)
            } else {
                gray(63)
            },
            action: foreground,
            action_text: background,
            cancel: if dark {
                alpha(Color::WHITE, 0.3)
            } else {
                alpha(Color::BLACK, 0.08)
            },
            close,
            close_border,
            close_text,
            close_hover,
            close_hover_border,
            radius: tokens.radius,
        }
    }
}

pub(super) fn styled(props: &ToasterProps, notice: &Notice) -> bool {
    !props.unstyled && !notice.options.unstyled.unwrap_or_default() && notice.custom.is_none()
}

fn gray(value: u8) -> Color {
    rgb(value, value, value)
}
fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::rgba(r, g, b, 1.0)
}

fn rich(mode: Mode, kind: SonnerKind) -> Option<(Color, Color, Color)> {
    use Mode::*;
    use SonnerKind::*;
    Some(match (mode, kind) {
        (Light, Success) => (rgb(236, 253, 243), rgb(191, 252, 217), rgb(0, 138, 46)),
        (Light, Info) => (rgb(240, 248, 255), rgb(221, 231, 253), rgb(9, 115, 220)),
        (Light, Warning) => (rgb(255, 252, 240), rgb(251, 238, 177), rgb(220, 118, 9)),
        (Light, Error) => (rgb(255, 240, 240), rgb(255, 224, 225), rgb(230, 0, 0)),
        (Dark, Success) => (rgb(0, 31, 15), rgb(0, 61, 28), rgb(89, 243, 166)),
        (Dark, Info) => (rgb(0, 13, 31), rgb(25, 35, 62), rgb(88, 150, 243)),
        (Dark, Warning) => (rgb(29, 31, 0), rgb(46, 46, 0), rgb(243, 207, 88)),
        (Dark, Error) => (rgb(45, 6, 7), rgb(77, 4, 8), rgb(255, 158, 161)),
        _ => return None,
    })
}

pub(super) const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18M6 6l12 12"/></svg>"#;

pub(super) fn icon(kind: SonnerKind) -> Option<String> {
    let path = match kind {
        SonnerKind::Success => r#"<circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/>"#,
        SonnerKind::Info => r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4m0-4h.01"/>"#,
        SonnerKind::Warning => {
            r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.46 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4m0 4h.01"/>"#
        }
        SonnerKind::Error => r#"<path d="M8 2h8l6 6v8l-6 6H8l-6-6V8zM9 9l6 6m0-6-6 6"/>"#,
        SonnerKind::Default | SonnerKind::Loading => return None,
    };
    Some(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{path}</svg>"#
    ))
}
