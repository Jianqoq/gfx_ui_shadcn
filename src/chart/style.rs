use crate::theme::{Mode, Theme, Tokens};
use gfx_ui::{Color, elements::SvgDocument, var::State};
use std::collections::BTreeMap;

/// The named chart colors in the active shadcn theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartToken {
    One,
    Two,
    Three,
    Four,
    Five,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChartPaint {
    Color(Color),
    Token(ChartToken),
}

impl ChartPaint {
    fn resolve(self, tokens: Tokens) -> Color {
        match self {
            Self::Color(color) => color,
            Self::Token(ChartToken::One) => tokens.chart_1,
            Self::Token(ChartToken::Two) => tokens.chart_2,
            Self::Token(ChartToken::Three) => tokens.chart_3,
            Self::Token(ChartToken::Four) => tokens.chart_4,
            Self::Token(ChartToken::Five) => tokens.chart_5,
        }
    }
}

/// Per-series color declarations, including independent light and dark values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartColor {
    light: ChartPaint,
    dark: ChartPaint,
}

impl ChartColor {
    pub const fn themed(light: ChartPaint, dark: ChartPaint) -> Self {
        Self { light, dark }
    }

    pub(super) fn resolve(self, tokens: Tokens) -> Color {
        match tokens.mode {
            Mode::Light => self.light,
            Mode::Dark => self.dark,
        }
        .resolve(tokens)
    }
}

impl From<Color> for ChartColor {
    fn from(value: Color) -> Self {
        Self::themed(ChartPaint::Color(value), ChartPaint::Color(value))
    }
}

impl From<ChartToken> for ChartColor {
    fn from(value: ChartToken) -> Self {
        Self::themed(ChartPaint::Token(value), ChartPaint::Token(value))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartSeriesStyle {
    pub label: Option<String>,
    pub color: Option<ChartColor>,
    /// A native SVG icon. Its currentColor follows the containing text.
    pub icon: Option<String>,
}

pub type ChartConfig = BTreeMap<String, ChartSeriesStyle>;

/// The shared configuration for a native plot, tooltip, or legend.
#[derive(Clone)]
pub struct ChartStyle {
    pub(super) theme: Theme,
    pub(super) config: State<ChartConfig>,
}

impl ChartStyle {
    pub fn new(theme: &Theme, config: ChartConfig) -> gfx_ui::errors::Result<Self> {
        validate(&config)?;
        Ok(Self {
            theme: theme.clone(),
            config: State::new(config),
        })
    }

    /// Recolors the existing plot and updates the labels and icons in its content.
    pub fn set_config(&self, config: ChartConfig) -> gfx_ui::errors::Result<()> {
        validate(&config)?;
        self.config.set_if_changed(config);
        Ok(())
    }

    pub fn color(&self, key: &str) -> Option<Color> {
        self.config
            .get_ref()
            .get(key)?
            .color
            .map(|color| color.resolve(self.theme.tokens.get_val()))
    }
}

fn validate(config: &ChartConfig) -> gfx_ui::errors::Result<()> {
    for style in config.values() {
        if let Some(icon) = &style.icon {
            SvgDocument::parse(icon, Color::BLACK)?;
        }
    }
    Ok(())
}

pub(super) fn paint(config: &ChartConfig, tokens: Tokens, key: &str, index: usize) -> Color {
    config.get(key).and_then(|style| style.color).map_or_else(
        || {
            [
                tokens.chart_1,
                tokens.chart_2,
                tokens.chart_3,
                tokens.chart_4,
                tokens.chart_5,
            ][index % 5]
        },
        |color| color.resolve(tokens),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_switches_custom_series_color_and_invalid_asset_keeps_configuration() {
        let theme = Theme::default();
        let style = ChartStyle::new(
            &theme,
            ChartConfig::from([(
                "amount".into(),
                ChartSeriesStyle {
                    color: Some(ChartColor::themed(
                        ChartPaint::Token(ChartToken::Two),
                        ChartPaint::Color(Color::BLACK),
                    )),
                    ..Default::default()
                },
            )]),
        )
        .unwrap();
        assert_eq!(style.color("amount"), Some(theme.tokens.get_val().chart_2));
        theme.set_mode(Mode::Dark);
        assert_eq!(style.color("amount"), Some(Color::BLACK));
        assert!(
            style
                .set_config(ChartConfig::from([(
                    "amount".into(),
                    ChartSeriesStyle {
                        icon: Some("invalid SVG".into()),
                        ..Default::default()
                    }
                )]))
                .is_err()
        );
        assert_eq!(style.color("amount"), Some(Color::BLACK));
    }
}
