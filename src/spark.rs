//! Sparklines: tiny trend charts with no axes, for tables, READMEs and dashboards.

use crate::chart::{esc, px, value, ChartError};
use crate::theme::Theme;
use std::fmt::Write as _;

/// A small line (with a soft fill) that shows the shape of a series at a glance.
///
/// The background is transparent by default, so a sparkline sits on any page,
/// light or dark. The last value gets a dot.
///
/// ```
/// use atlas_chart::Sparkline;
/// let svg = Sparkline::new([3.0, 4.5, 4.1, 5.8, 6.2, 5.9, 7.4]).to_svg().unwrap();
/// assert!(svg.contains("<svg"));
/// ```
#[derive(Debug, Clone)]
pub struct Sparkline {
    values: Vec<f64>,
    width: u32,
    height: u32,
    theme: Theme,
    color: Option<String>,
    fill: bool,
    background: bool,
    label: Option<String>,
}

impl Sparkline {
    pub fn new(values: impl IntoIterator<Item = f64>) -> Sparkline {
        Sparkline {
            values: values.into_iter().collect(),
            width: 160,
            height: 40,
            theme: Theme::dark(),
            color: None,
            fill: true,
            background: false,
            label: None,
        }
    }

    /// Size in pixels (default 160 × 40).
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width.max(24);
        self.height = height.max(12);
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Line color (default: the theme's first series color).
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Turns the soft area fill under the line on or off (default on).
    pub fn fill(mut self, yes: bool) -> Self {
        self.fill = yes;
        self
    }

    /// Paints the theme background instead of leaving it transparent.
    pub fn background(mut self, yes: bool) -> Self {
        self.background = yes;
        self
    }

    /// What the series is, for screen readers and the hover title ("Daily active users").
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn to_svg(&self) -> Result<String, ChartError> {
        let finite: Vec<f64> = self.values.iter().copied().filter(|v| v.is_finite()).collect();
        if finite.is_empty() {
            return Err(ChartError::NoData);
        }
        let (w, h) = (self.width as f64, self.height as f64);
        let pad = 6.0;
        let lo = finite.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let n = self.values.len();
        let x = |i: usize| {
            if n == 1 {
                w / 2.0
            } else {
                pad + (w - 2.0 * pad) * i as f64 / (n - 1) as f64
            }
        };
        let y = |v: f64| {
            if (hi - lo).abs() < f64::EPSILON {
                h / 2.0
            } else {
                h - pad - (v - lo) / (hi - lo) * (h - 2.0 * pad)
            }
        };
        let color = self.color.clone().unwrap_or_else(|| self.theme.series[0].clone());

        let label = self.label.clone().unwrap_or_else(|| "Sparkline".into());
        let first = finite[0];
        let last = finite[finite.len() - 1];
        let desc = format!(
            "{label}: {} values, from {} to {}, lowest {}, highest {}.",
            finite.len(),
            value(first),
            value(last),
            value(lo),
            value(hi)
        );

        let mut out = String::new();
        let _ = write!(
            out,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-labelledby="spark-title spark-desc"><title id="spark-title">{}</title><desc id="spark-desc">{}</desc>"#,
            esc(&label),
            esc(&desc),
            w = self.width,
            h = self.height
        );
        if self.background {
            let _ = write!(
                out,
                r#"<rect width="100%" height="100%" rx="6" fill="{}"/>"#,
                self.theme.background
            );
        }

        // Runs of finite values; gaps break the line.
        let mut runs: Vec<Vec<(f64, f64)>> = vec![Vec::new()];
        for (i, v) in self.values.iter().enumerate() {
            if v.is_finite() {
                runs.last_mut().unwrap().push((x(i), y(*v)));
            } else if !runs.last().unwrap().is_empty() {
                runs.push(Vec::new());
            }
        }
        runs.retain(|r| !r.is_empty());

        for run in &runs {
            let line: Vec<String> = run
                .iter()
                .enumerate()
                .map(|(k, (px_, py))| format!("{}{} {}", if k == 0 { "M" } else { "L" }, px(*px_), px(*py)))
                .collect();
            if self.fill && run.len() > 1 {
                let _ = write!(
                    out,
                    r#"<path d="{} L{} {} L{} {} Z" fill="{color}" fill-opacity="0.16"/>"#,
                    line.join(" "),
                    px(run[run.len() - 1].0),
                    px(h - pad / 2.0),
                    px(run[0].0),
                    px(h - pad / 2.0)
                );
            }
            let _ = write!(
                out,
                r#"<path d="{}" fill="none" stroke="{color}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>"#,
                line.join(" ")
            );
        }

        if let Some((i, v)) = self.values.iter().enumerate().rev().find(|(_, v)| v.is_finite()) {
            let ring = if self.background {
                self.theme.background.as_str()
            } else {
                "none"
            };
            let _ = write!(
                out,
                r#"<circle cx="{}" cy="{}" r="3" fill="{color}" stroke="{ring}" stroke-width="2"><title>Latest: {}</title></circle>"#,
                px(x(i)),
                px(y(*v)),
                value(*v)
            );
        }
        out.push_str("</svg>\n");
        Ok(out)
    }
}
