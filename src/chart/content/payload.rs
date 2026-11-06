use crate::chart::style::{ChartConfig, ChartSeriesStyle};
use gfx_ui::Color;
use std::{collections::BTreeMap, rc::Rc};

#[derive(Clone, Debug, PartialEq)]
pub enum ChartValue {
    Number(f64),
    Text(String),
}

/// A typed native equivalent of an entry supplied to the shadcn tooltip or legend.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartPayload {
    pub name: Option<String>,
    pub data_key: Option<String>,
    pub value: Option<ChartValue>,
    pub color: Option<Color>,
    pub fill: Option<Color>,
    pub hidden: bool,
    pub fields: BTreeMap<String, String>,
    pub datum_fields: BTreeMap<String, String>,
}

impl ChartPayload {
    pub fn series(key: &str, value: Option<ChartValue>, color: Color) -> Self {
        Self {
            name: Some(key.to_owned()),
            data_key: Some(key.to_owned()),
            value,
            color: Some(color),
            ..Default::default()
        }
    }

    fn field(&self, key: &str) -> Option<&str> {
        let built_in = match key {
            "name" => self.name.as_deref(),
            "dataKey" => self.data_key.as_deref(),
            _ => None,
        };
        built_in
            .or_else(|| self.fields.get(key).map(String::as_str))
            .or_else(|| self.datum_fields.get(key).map(String::as_str))
    }

    fn config<'a>(&self, config: &'a ChartConfig, key: &str) -> Option<&'a ChartSeriesStyle> {
        self.field(key)
            .and_then(|value| config.get(value))
            .or_else(|| config.get(key))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartTooltipData {
    pub active: bool,
    pub label: Option<String>,
    pub payload: Vec<ChartPayload>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartIndicator {
    #[default]
    Dot,
    Line,
    Dashed,
}

pub type ChartTooltipFormatter = Rc<dyn Fn(&ChartValue, &str, &ChartPayload, usize) -> String>;
pub type ChartTooltipLabelFormatter = Rc<dyn Fn(Option<&str>, &[ChartPayload]) -> Option<String>>;

#[derive(Clone)]
pub struct ChartTooltipOptions {
    pub hide_label: bool,
    pub hide_indicator: bool,
    pub indicator: ChartIndicator,
    pub name_key: Option<String>,
    pub label_key: Option<String>,
    pub color: Option<Color>,
    pub cursor: bool,
    pub formatter: Option<ChartTooltipFormatter>,
    pub label_formatter: Option<ChartTooltipLabelFormatter>,
}

impl Default for ChartTooltipOptions {
    fn default() -> Self {
        Self {
            hide_label: false,
            hide_indicator: false,
            indicator: ChartIndicator::Dot,
            name_key: None,
            label_key: None,
            color: None,
            cursor: true,
            formatter: None,
            label_formatter: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChartLegendOptions {
    pub hide_icon: bool,
    pub name_key: Option<String>,
    pub at_top: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Marker {
    Swatch(ChartIndicator, Color),
    Icon(String),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub name: Option<String>,
    pub heading: Option<String>,
    pub value: Option<String>,
    pub marker: Option<Marker>,
    pub nested: bool,
}

impl Row {
    pub fn icon(&self) -> Option<&str> {
        match &self.marker {
            Some(Marker::Icon(svg)) => Some(svg),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Tooltip {
    pub visible: bool,
    pub heading: Option<String>,
    pub rows: Vec<Row>,
}

impl Tooltip {
    pub(super) fn text(&self) -> String {
        self.heading
            .iter()
            .chain(
                self.rows
                    .iter()
                    .flat_map(|row| row.heading.iter().chain(&row.name).chain(&row.value)),
            )
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn label(style: Option<&ChartSeriesStyle>) -> Option<&str> {
    style.and_then(|style| style.label.as_deref())
}

fn icon(style: Option<&ChartSeriesStyle>) -> Option<Marker> {
    style.and_then(|style| style.icon.clone()).map(Marker::Icon)
}

pub(super) fn tooltip(
    config: &ChartConfig,
    data: &ChartTooltipData,
    options: &ChartTooltipOptions,
) -> Tooltip {
    let Some(first) = data.payload.first().filter(|_| data.active) else {
        return Tooltip::default();
    };
    let key = options
        .label_key
        .as_deref()
        .or(first.data_key.as_deref())
        .or(first.name.as_deref())
        .unwrap_or("value");
    let heading = if options.hide_label {
        None
    } else {
        let heading = match (options.label_key.as_ref(), data.label.as_deref()) {
            (None, Some(text)) => label(config.get(text)).or(Some(text)),
            _ => label(first.config(config, key)),
        };
        match &options.label_formatter {
            Some(format) => format(heading, &data.payload),
            None => heading.filter(|label| !label.is_empty()).map(str::to_owned),
        }
    };
    let nested = data.payload.len() == 1 && options.indicator != ChartIndicator::Dot;
    let rows = data
        .payload
        .iter()
        .filter(|entry| !entry.hidden)
        .enumerate()
        .map(|(index, entry)| {
            let key = options
                .name_key
                .as_deref()
                .or(entry.name.as_deref())
                .or(entry.data_key.as_deref())
                .unwrap_or("value");
            let style = entry.config(config, key);
            if let (Some(format), Some(value), Some(name)) = (
                &options.formatter,
                &entry.value,
                entry.name.as_deref().filter(|s| !s.is_empty()),
            ) {
                return Row {
                    name: Some(format(value, name, entry, index)),
                    heading: None,
                    value: None,
                    marker: None,
                    nested: false,
                };
            }
            let marker = icon(style).or_else(|| {
                if options.hide_indicator {
                    None
                } else {
                    let color = options
                        .color
                        .or(entry.fill)
                        .or(entry.color)
                        .unwrap_or(Color::TRANSPARENT);
                    Some(Marker::Swatch(options.indicator, color))
                }
            });
            Row {
                name: label(style)
                    .map(str::to_owned)
                    .or_else(|| entry.name.clone()),
                heading: nested.then(|| heading.clone()).flatten(),
                value: entry.value.as_ref().map(|value| match value {
                    ChartValue::Number(number) => format_number(*number),
                    ChartValue::Text(text) => text.clone(),
                }),
                marker,
                nested,
            }
        })
        .collect();
    Tooltip {
        visible: true,
        heading: if nested { None } else { heading },
        rows,
    }
}

pub(super) fn legend_rows(
    config: &ChartConfig,
    entries: &[ChartPayload],
    options: &ChartLegendOptions,
) -> Vec<Row> {
    entries
        .iter()
        .filter(|entry| !entry.hidden)
        .map(|entry| {
            let key = options
                .name_key
                .as_deref()
                .or(entry.data_key.as_deref())
                .unwrap_or("value");
            let style = entry.config(config, key);
            Row {
                name: label(style).map(str::to_owned),
                heading: None,
                value: None,
                marker: if options.hide_icon { None } else { icon(style) }.or_else(|| {
                    Some(Marker::Swatch(
                        ChartIndicator::Dot,
                        entry.color.unwrap_or(Color::TRANSPARENT),
                    ))
                }),
                nested: false,
            }
        })
        .collect()
}

fn format_number(number: f64) -> String {
    if number.is_nan() {
        return "NaN".into();
    }
    if number.is_infinite() {
        return if number.is_sign_negative() {
            "-∞"
        } else {
            "∞"
        }
        .into();
    }
    let absolute = number.abs();
    let rounded = if absolute < 1e12 {
        (absolute * 1000.0).round() / 1000.0
    } else {
        absolute
    };
    let decimal = format!("{rounded:.3}");
    let (integer, fraction) = decimal.split_once('.').unwrap();
    let mut out = String::with_capacity(decimal.len() + integer.len() / 3);
    if number.is_sign_negative() {
        out.push('-');
    }
    for (index, digit) in integer.bytes().enumerate() {
        if index != 0 && (integer.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(char::from(digit));
    }
    let fraction = fraction.trim_end_matches('0');
    if !fraction.is_empty() {
        out.push('.');
        out.push_str(fraction);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label_style(name: &str) -> ChartSeriesStyle {
        ChartSeriesStyle {
            label: Some(name.into()),
            ..Default::default()
        }
    }

    #[test]
    fn payload_lookup_prefers_direct_fields_and_falls_back_to_requested_key() {
        let config = ChartConfig::from([
            ("target".into(), label_style("Fallback")),
            ("outer".into(), label_style("Outside")),
            ("inner".into(), label_style("Inside")),
        ]);
        let mut data = ChartTooltipData {
            active: true,
            label: None,
            payload: vec![ChartPayload::series(
                "speed",
                Some(ChartValue::Number(0.0)),
                Color::BLACK,
            )],
        };
        data.payload[0]
            .fields
            .insert("target".into(), "outer".into());
        data.payload[0]
            .datum_fields
            .insert("target".into(), "inner".into());
        let opts = ChartTooltipOptions {
            name_key: Some("target".into()),
            label_key: Some("target".into()),
            indicator: ChartIndicator::Line,
            ..Default::default()
        };
        let result = tooltip(&config, &data, &opts);
        assert_eq!(result.heading, None);
        assert_eq!(result.rows[0].heading.as_deref(), Some("Outside"));
        assert_eq!(result.rows[0].name.as_deref(), Some("Outside"));
        assert_eq!(result.rows[0].value.as_deref(), Some("0"));
        data.payload[0].fields.clear();
        assert_eq!(
            tooltip(&config, &data, &opts).rows[0].heading.as_deref(),
            Some("Inside")
        );
        data.payload[0]
            .fields
            .insert("target".into(), "missing".into());
        assert_eq!(
            tooltip(&config, &data, &opts).rows[0].heading.as_deref(),
            Some("Fallback")
        );
    }

    #[test]
    fn hidden_entries_do_not_change_label_nesting_or_formatter_indexes() {
        let mut hidden = ChartPayload::series("ignored", None, Color::BLACK);
        hidden.hidden = true;
        let data = ChartTooltipData {
            active: true,
            label: Some("April".into()),
            payload: vec![
                hidden,
                ChartPayload::series("value", Some(ChartValue::Number(10.0)), Color::BLACK),
            ],
        };
        let opts = ChartTooltipOptions {
            indicator: ChartIndicator::Dashed,
            formatter: Some(Rc::new(|_, name, _, index| format!("{index} {name}"))),
            ..Default::default()
        };
        let result = tooltip(&ChartConfig::new(), &data, &opts);
        assert_eq!(result.heading.as_deref(), Some("April"));
        assert_eq!(result.rows[0].name.as_deref(), Some("0 value"));
        assert_eq!(result.rows[0].marker, None);
    }

    #[test]
    fn legend_uses_configured_label_only_and_keeps_swatch_when_icon_is_hidden() {
        let config = ChartConfig::from([(
            "second".into(),
            ChartSeriesStyle {
                label: Some("Second".into()),
                icon: Some("<svg/>".into()),
                color: None,
            },
        )]);
        let entries = [
            ChartPayload::series("first", None, Color::WHITE),
            ChartPayload::series("second", None, Color::BLACK),
        ];
        let rows = legend_rows(&config, &entries, &ChartLegendOptions::default());
        assert_eq!(rows[0].name, None);
        assert_eq!(rows[1].marker, Some(Marker::Icon("<svg/>".into())));
        let rows = legend_rows(
            &config,
            &entries,
            &ChartLegendOptions {
                hide_icon: true,
                ..Default::default()
            },
        );
        assert_eq!(
            rows[1].marker,
            Some(Marker::Swatch(ChartIndicator::Dot, Color::BLACK))
        );
    }

    #[test]
    fn tooltip_number_keeps_zero_sign_and_groups_rounded_digits() {
        assert_eq!(format_number(-0.0), "-0");
        assert_eq!(format_number(1234567.09956), "1,234,567.1");
        assert_eq!(format_number(999.9999), "1,000");
        assert_eq!(format_number(f64::NEG_INFINITY), "-∞");
    }
}
