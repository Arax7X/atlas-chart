//! Axis scales: "nice" tick values and compact number labels.

/// Rounds `x` to 1, 2, 5 or 10 times a power of ten.
fn nice_number(x: f64, round: bool) -> f64 {
    if x <= 0.0 || !x.is_finite() {
        return 1.0;
    }
    let exp = x.log10().floor();
    let f = x / 10f64.powf(exp);
    let nf = if round {
        if f < 1.5 {
            1.0
        } else if f < 3.0 {
            2.0
        } else if f < 7.0 {
            5.0
        } else {
            10.0
        }
    } else if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    nf * 10f64.powf(exp)
}

/// Evenly spaced, human-friendly tick values covering `min..=max`.
#[derive(Debug, Clone, PartialEq)]
pub struct Ticks {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub values: Vec<f64>,
}

impl Ticks {
    /// Builds ticks for the data range, aiming for about `target` ticks.
    ///
    /// ```
    /// let t = atlas_chart::scale::Ticks::new(3.2, 97.0, 5);
    /// assert_eq!(t.values, vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
    /// ```
    pub fn new(min: f64, max: f64, target: usize) -> Ticks {
        let (mut min, mut max) = if min <= max { (min, max) } else { (max, min) };
        if !min.is_finite() || !max.is_finite() {
            min = 0.0;
            max = 1.0;
        }
        // Keep `max - min` finite for absurdly large values.
        min = min.clamp(-1e300, 1e300);
        max = max.clamp(-1e300, 1e300);
        if (max - min).abs() < f64::EPSILON {
            let pad = if min == 0.0 { 1.0 } else { min.abs() * 0.1 };
            min -= pad;
            max += pad;
        }
        let target = target.max(2) as f64;
        let range = nice_number(max - min, false);
        let step = nice_number(range / (target - 1.0), true);
        let lo = (min / step).floor() * step;
        let hi = (max / step).ceil() * step;
        let decimals = decimals_for(step);
        let count = ((hi - lo) / step).round() as usize;
        let values = (0..=count)
            .map(|i| round_to(lo + i as f64 * step, decimals))
            .collect();
        Ticks {
            min: round_to(lo, decimals),
            max: round_to(hi, decimals),
            step,
            values,
        }
    }

    /// Formats a tick value with as many decimals as the step needs,
    /// using k / M / B for large numbers.
    pub fn label(&self, v: f64) -> String {
        format_scaled(v, self.step, self.min.abs().max(self.max.abs()))
    }
}

/// How many decimals it takes to write `step` exactly (0.05 needs 2).
fn decimals_for(step: f64) -> usize {
    let step = step.abs();
    if step == 0.0 || !step.is_finite() {
        return 0;
    }
    (0..=12)
        .find(|&d| {
            let scaled = step * 10f64.powi(d as i32);
            (scaled - scaled.round()).abs() < 1e-6 * scaled
        })
        .unwrap_or(12)
}

fn round_to(v: f64, decimals: usize) -> f64 {
    let m = 10f64.powi(decimals.min(12) as i32);
    let r = (v * m).round() / m;
    if r == 0.0 {
        0.0 // avoid "-0"
    } else {
        r
    }
}

/// Compact number label, precise enough to tell steps apart:
/// `20000` with step 5000 is `20k`, `2500000` with step 500000 is `2.5M`.
pub fn format_number(v: f64, step: f64) -> String {
    format_scaled(v, step, v.abs().max(step.abs()))
}

/// Formats `v` using a unit chosen from `extent`, so a whole axis shares one unit.
fn format_scaled(v: f64, step: f64, extent: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    // A unit is only worth it while the steps stay short in it: from
    // 1,000,000 to 1,000,001 writing millions would need seven decimals.
    let (unit, suffix) = [(1e9, 1e9, "B"), (1e6, 1e6, "M"), (1e4, 1e3, "k")]
        .into_iter()
        .find(|&(from, unit, _)| extent >= from && decimals_for(step / unit) <= 3)
        .map_or((1.0, ""), |(_, unit, suffix)| (unit, suffix));
    let mut s = format!("{:.*}", decimals_for(step / unit), v / unit);
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s.remove(0);
    }
    format!("{s}{suffix}")
}

/// Maps a value from a data range onto a pixel range.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Linear {
    pub d0: f64,
    pub d1: f64,
    pub r0: f64,
    pub r1: f64,
}

impl Linear {
    pub(crate) fn map(&self, v: f64) -> f64 {
        if (self.d1 - self.d0).abs() < f64::EPSILON {
            return (self.r0 + self.r1) / 2.0;
        }
        self.r0 + (v - self.d0) / (self.d1 - self.d0) * (self.r1 - self.r0)
    }
}
