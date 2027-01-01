//! Horizontal bar charts: rankings and long category names.

use crate::chart::{esc, px, text_width, value, ChartError};
use crate::scale::{Linear, Ticks};
use crate::theme::Theme;
use std::fmt::Write as _;

/// Sort order for [`BarList`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Keep the order the items were added in.
    AsGiven,
    /// Largest first, the usual choice for a ranking.
    Descending,
    /// Smallest first.
    Ascending,
}

/// A horizontal bar chart: one bar per labeled item, values written at the bar ends.
///
/// The height grows with the number of items, so long lists stay readable.
///
/// ```
/// use atlas_chart::{BarList, Order};
/// let svg = BarList::new()
///     .title("Top pages")
///     .item("/pricing", 4210.0)
///     .item("/docs/getting-started", 3180.0)
///     .item("/blog/launch", 2950.0)
///     .order(Order::Descending)
///     .to_svg()
///     .unwrap();
/// assert!(svg.contains("/docs/getting-started"));
/// ```
#[derive(Debug, Clone)]
pub struct BarList {
    title: Option<String>,
    subtitle: Option<String>,
    x_label: Option<String>,
    items: Vec<(String, f64)>,
    order: Order,
    top: Option<usize>,
    width: u32,
    theme: Theme,
}

impl Default for BarList {
    fn default() -> Self {
        BarList::new()
    }
}

impl BarList {
    pub fn new() -> BarList {
        BarList {
            title: None,
            subtitle: None,
            x_label: None,
            items: Vec::new(),
            order: Order::AsGiven,
            top: None,
            width: 760,
            theme: Theme::dark(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Label under the value axis (units, for example "Visits").
    pub fn x_label(mut self, label: impl Into<String>) -> Self {
        self.x_label = Some(label.into());
        self
    }

    pub fn item(mut self, label: impl Into<String>, value: f64) -> Self {
        self.items.push((label.into(), value));
        self
    }

    pub fn items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = (S, f64)>,
        S: Into<String>,
    {
        self.items.extend(items.into_iter().map(|(l, v)| (l.into(), v)));
        self
    }

    pub fn order(mut self, order: Order) -> Self {
        self.order = order;
        self
    }

    /// Keeps only the first `n` items after sorting.
    pub fn top(mut self, n: usize) -> Self {
        self.top = Some(n.max(1));
        self
    }

    /// Width in pixels (default 760). The height follows the number of items.
    pub fn width(mut self, width: u32) -> Self {
        self.width = width.max(320);
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    pub fn to_svg(&self) -> Result<String, ChartError> {
        let mut items: Vec<(String, f64)> = self
            .items
            .iter()
            .filter(|(_, v)| v.is_finite())
            .cloned()
            .collect();
        if items.is_empty() {
            return Err(ChartError::NoData);
        }
        match self.order {
            Order::Descending => items.sort_by(|a, b| b.1.total_cmp(&a.1)),
            Order::Ascending => items.sort_by(|a, b| a.1.total_cmp(&b.1)),
            Order::AsGiven => {}
        }
        if let Some(n) = self.top {
            items.truncate(n);
        }

        let t = &self.theme;
        let w = self.width as f64;
        let row = 30.0;
        let thickness = 18.0;

        let mut top = 24.0;
        if self.title.is_some() {
            top += 30.0;
        }
        if self.subtitle.is_some() {
            top += 20.0;
        }
        top += 10.0;
        let plot_h = row * items.len() as f64;
        let h = top + plot_h + 40.0 + if self.x_label.is_some() { 22.0 } else { 0.0 };

        let lo = items.iter().map(|i| i.1).fold(0.0, f64::min);
        let hi = items.iter().map(|i| i.1).fold(0.0, f64::max);
        let ticks = Ticks::new(lo, hi, ((w - 300.0) / 90.0).round().clamp(4.0, 8.0) as usize);

        let label_w = items
            .iter()
            .map(|i| text_width(&i.0, 13.0))
            .fold(0.0, f64::max)
            .min(w * 0.4);
        let value_w = items
            .iter()
            .map(|i| text_width(&value(i.1), 12.0))
            .fold(0.0, f64::max);
        // A negative bar writes its value on the left of its end, which needs
        // its own room beside the names.
        let minus_w = items
            .iter()
            .filter(|i| i.1 < 0.0)
            .map(|i| text_width(&value(i.1), 12.0) + 10.0)
            .fold(0.0, f64::max);
        let left = 24.0 + label_w + 14.0 + minus_w;
        let right = w - 24.0 - value_w - 10.0;
        let xs = Linear {
            d0: ticks.min,
            d1: ticks.max,
            r0: left,
            r1: right,
        };
        let zero = xs.map(0.0);

        let mut out = String::new();
        let title = self.title.clone().unwrap_or_else(|| "Bar chart".into());
        let mut desc = format!("Horizontal bar chart with {} items.", items.len());
        for (l, v) in items.iter().take(12) {
            let _ = write!(desc, " {l}: {}.", value(*v));
        }
        let _ = write!(
            out,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-labelledby="chart-title chart-desc" font-family="{}"><title id="chart-title">{}</title><desc id="chart-desc">{}</desc><rect width="100%" height="100%" rx="14" fill="{}"/>"#,
            esc(&t.font),
            esc(&title),
            esc(&desc),
            t.background,
            w = self.width,
            h = px(h),
        );

        let mut y = 24.0;
        if let Some(title) = &self.title {
            y += 18.0;
            let _ = write!(
                out,
                r#"<text x="24" y="{}" font-size="18" font-weight="650" fill="{}">{}</text>"#,
                px(y),
                t.text,
                esc(title)
            );
            y += 12.0;
        }
        if let Some(sub) = &self.subtitle {
            y += 14.0;
            let _ = write!(
                out,
                r#"<text x="24" y="{}" font-size="13" fill="{}">{}</text>"#,
                px(y),
                t.muted,
                esc(sub)
            );
        }

        // Value grid and axis labels.
        let _ = write!(out, r#"<g font-size="12" fill="{}">"#, t.muted);
        for v in &ticks.values {
            let gx = xs.map(*v);
            let _ = write!(
                out,
                r#"<line x1="{x}" x2="{x}" y1="{}" y2="{}" stroke="{}"/><text x="{x}" y="{}" text-anchor="middle">{}</text>"#,
                px(top - 4.0),
                px(top + plot_h),
                if *v == 0.0 { &t.axis } else { &t.grid },
                px(top + plot_h + 20.0),
                esc(&ticks.label(*v)),
                x = px(gx)
            );
        }
        if let Some(label) = &self.x_label {
            let _ = write!(
                out,
                r#"<text x="{}" y="{}" text-anchor="middle">{}</text>"#,
                px((left + right) / 2.0),
                px(h - 14.0),
                esc(label)
            );
        }
        out.push_str("</g>");

        // Bars, category labels and value labels.
        let color = &t.series[0];
        for (i, (label, v)) in items.iter().enumerate() {
            let cy = top + row * (i as f64 + 0.5);
            let x_end = xs.map(*v);
            let (x0, x1) = if *v >= 0.0 { (zero, x_end) } else { (x_end, zero) };
            let shown = shorten(label, label_w, 13.0);
            let _ = write!(
                out,
                r#"<text x="{}" y="{}" font-size="13" fill="{}" text-anchor="end" dominant-baseline="middle">{}</text>"#,
                px(left - minus_w - 14.0),
                px(cy),
                t.text,
                esc(&shown)
            );
            let _ = write!(
                out,
                r#"<path d="{}" fill="{color}"><title>{}: {}</title></path>"#,
                hbar_path(x0, x1, cy - thickness / 2.0, thickness, *v >= 0.0),
                esc(label),
                value(*v)
            );
            let (vx, anchor) = if *v >= 0.0 {
                (x1 + 8.0, "start")
            } else {
                (x0 - 8.0, "end")
            };
            let _ = write!(
                out,
                r#"<text x="{}" y="{}" font-size="12" fill="{}" text-anchor="{anchor}" dominant-baseline="middle">{}</text>"#,
                px(vx),
                px(cy),
                t.text,
                esc(&value(*v))
            );
        }

        out.push_str("</svg>\n");
        Ok(out)
    }
}

/// Cuts a label to fit `max_w`, ending it with "…".
fn shorten(label: &str, max_w: f64, size: f64) -> String {
    if text_width(label, size) <= max_w {
        return label.to_string();
    }
    let mut s = String::new();
    for c in label.chars() {
        if text_width(&format!("{s}{c}…"), size) > max_w {
            break;
        }
        s.push(c);
    }
    format!("{s}…")
}

/// A horizontal bar with 4px rounded corners at its data end.
fn hbar_path(x0: f64, x1: f64, y: f64, h: f64, positive: bool) -> String {
    let w = (x1 - x0).max(0.0);
    let r = 4.0f64.min(h / 2.0).min(w);
    if positive {
        format!(
            "M{} {} H{} Q{} {} {} {} V{} Q{} {} {} {} H{} Z",
            px(x0),
            px(y),
            px(x1 - r),
            px(x1),
            px(y),
            px(x1),
            px(y + r),
            px(y + h - r),
            px(x1),
            px(y + h),
            px(x1 - r),
            px(y + h),
            px(x0)
        )
    } else {
        format!(
            "M{} {} H{} Q{} {} {} {} V{} Q{} {} {} {} H{} Z",
            px(x1),
            px(y),
            px(x0 + r),
            px(x0),
            px(y),
            px(x0),
            px(y + r),
            px(y + h - r),
            px(x0),
            px(y + h),
            px(x0 + r),
            px(y + h),
            px(x1)
        )
    }
}
