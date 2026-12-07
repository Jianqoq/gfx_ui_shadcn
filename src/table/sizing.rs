//! Authored border-box inline sizes consumed by the shared table formatter.
use gfx_ui::lib::taffy::{ExpandedLengthPercentageAuto, LengthPercentageAuto};

/// Inline width, minimum and maximum declarations for a Table, TableHead or TableCell.
///
/// Omit the width to use the source default. An explicit auto width uses intrinsic sizing.
/// Auto minimum and maximum values leave their constraints unset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableInlineSizing {
    pub(super) width: Option<LengthPercentageAuto>,
    pub(super) min: LengthPercentageAuto,
    pub(super) max: LengthPercentageAuto,
}

impl Default for TableInlineSizing {
    fn default() -> Self {
        Self {
            width: None,
            min: LengthPercentageAuto::auto(),
            max: LengthPercentageAuto::auto(),
        }
    }
}

impl TableInlineSizing {
    pub fn new(
        width: Option<LengthPercentageAuto>,
        min: LengthPercentageAuto,
        max: LengthPercentageAuto,
    ) -> anyhow::Result<Self> {
        validate(width, min, max)?;
        Ok(Self { width, min, max })
    }
}

/// Border-box height declarations. Grid minimum and maximum heights bound the table itself.
/// On a section, row or cell, the source's automatic layout uses only the height declaration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableBlockSizing {
    pub(super) height: Option<LengthPercentageAuto>,
    pub(super) min: LengthPercentageAuto,
    pub(super) max: LengthPercentageAuto,
}

impl Default for TableBlockSizing {
    fn default() -> Self {
        Self {
            height: None,
            min: LengthPercentageAuto::auto(),
            max: LengthPercentageAuto::auto(),
        }
    }
}

impl TableBlockSizing {
    pub fn new(
        height: Option<LengthPercentageAuto>,
        min: LengthPercentageAuto,
        max: LengthPercentageAuto,
    ) -> anyhow::Result<Self> {
        validate(height, min, max)?;
        Ok(Self { height, min, max })
    }
}

fn validate(
    preferred: Option<LengthPercentageAuto>,
    min: LengthPercentageAuto,
    max: LengthPercentageAuto,
) -> anyhow::Result<()> {
    for measure in preferred.into_iter().chain([min, max]) {
        match measure.expand() {
            ExpandedLengthPercentageAuto::Auto => {}
            ExpandedLengthPercentageAuto::Length(value)
            | ExpandedLengthPercentageAuto::Percent(value) => {
                anyhow::ensure!(
                    value.is_finite() && value >= 0.0,
                    "Table sizes must be finite and nonnegative"
                );
            }
            _ => anyhow::bail!("Table sizes support lengths, percentages and auto"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_sizing_rejects_negative_and_nonfinite_declarations() {
        for invalid in [-1.0, f32::INFINITY, f32::NAN] {
            let auto = LengthPercentageAuto::auto();
            let length = LengthPercentageAuto::length(invalid);
            let percent = LengthPercentageAuto::percent(invalid);
            assert!(TableInlineSizing::new(Some(length), auto, auto).is_err());
            assert!(TableInlineSizing::new(None, percent, auto).is_err());
            assert!(TableInlineSizing::new(None, auto, length).is_err());
        }
    }
}
