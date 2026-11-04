//! ECMAScript-compatible decimal rounding without approximate decimal scaling.
//! Derived from Base UI (c) 2019 Material-UI SAS, MIT; see upstream/LICENSE.base-ui.
pub(super) fn decimal_precision(value: f64) -> usize {
    // Finite inputs can overflow during step division. The source precision helper also treats
    // Infinity/NaN as having no decimal part, so its next increment can clamp back to the domain.
    if value == 0. || !value.is_finite() {
        return 0;
    }
    if value.abs() < 1. {
        let s = format!("{value:e}");
        let (mantissa, exponent) = s.split_once('e').unwrap();
        return mantissa.split_once('.').map_or(0, |(_, v)| v.len())
            + (-exponent.parse::<i32>().unwrap()) as usize;
    }
    let s = if value.abs() >= 1e21 {
        let s = format!("{value:e}");
        let (a, b) = s.split_once('e').unwrap();
        format!("{a}e+{b}")
    } else {
        value.to_string()
    };
    s.split_once('.').map_or(0, |(_, v)| v.len())
}
pub(super) fn round_to_step(value: f64, step: f64, min: f64) -> anyhow::Result<f64> {
    let quotient = (value - min) / step;
    // Math.round chooses the greater integer at negative as well as positive half steps.
    let floor = quotient.floor();
    let rounded = if quotient - floor >= 0.5 {
        floor + 1.
    } else {
        floor
    };
    fixed_number(
        rounded * step + min,
        decimal_precision(step).max(decimal_precision(min)),
    )
}
pub(super) fn fixed_number(value: f64, precision: usize) -> anyhow::Result<f64> {
    anyhow::ensure!(
        precision <= 100,
        "Slider decimal precision exceeds Number.toFixed's 100-digit domain"
    );
    if !value.is_finite() || value.abs() >= 1e21 {
        return Ok(value);
    }
    let magnitude = value.abs();
    let mut text = format!("{magnitude:.precision$}");
    let bits = magnitude.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let mantissa = (bits & ((1u64 << 52) - 1)) | if exponent == 0 { 0 } else { 1u64 << 52 };
    if mantissa != 0 {
        let zeros = mantissa.trailing_zeros();
        let power = if exponent == 0 {
            -1074
        } else {
            exponent - 1023 - 52
        };
        // Rust formats exact ties to even; Number.toFixed chooses the larger magnitude.
        // The binary exponent identifies a true decimal half without approximate scaling.
        if zeros as i32 + power + precision as i32 == -1 && (mantissa >> zeros) & 3 == 1 {
            let mut bytes = text.into_bytes();
            let mut carry = true;
            for digit in bytes.iter_mut().rev() {
                if *digit == b'.' {
                    continue;
                }
                if *digit == b'9' {
                    *digit = b'0';
                } else {
                    *digit += 1;
                    carry = false;
                    break;
                }
            }
            if carry {
                bytes.insert(0, b'1');
            }
            text = String::from_utf8(bytes).unwrap();
        }
    }
    let magnitude = text.parse::<f64>()?;
    Ok(if value < 0. { -magnitude } else { magnitude })
}
