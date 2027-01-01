//! Building and rendering charts to SVG.

use crate::scale::{Linear, Ticks};
use crate::theme::Theme;
use std::fmt::{self, Write as _};

/// How a category-based series is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Line,
    Area,
    Bar,
}

#[derive(Debug, Clone)]
struct Series {
    name: String,
    values: Vec<f64>,
    mark: Mark,
}

#[derive(Debug, Clone)]
struct PointSet {
    name: String,
    points: Vec<(f64, f64)>,
}

/// One open-high-low-close bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candle {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

/// Why a chart couldn't be rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChartError {
    /// Nothing to draw.
    NoData,
    /// Scatter points can't share a chart with category series or candles.
    MixedAxes,
    /// Too many series to tell apart by color.
    TooManySeries {
        max: usize,
        got: usize,
        hint: &'static str,
    },
    /// A series has a different number of values than there are labels.
    LengthMismatch {
        series: String,
        expected: usize,
        got: usize,
    },
}

impl fmt::Display for ChartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChartError::NoData => write!(f, "there is no data to plot"),
            ChartError::MixedAxes => write!(
                f,
                "scatter points can't be mixed with line, area, bar or candle data"
            ),
            ChartError::TooManySeries { max, got, hint } => {
                write!(f, "{got} series is too many to tell apart (max {max}); {hint}")
            }
            ChartError::LengthMismatch {
                series,
                expected,
                got,
            } => {
                write!(
                    f,
                    "series `{series}` has {got} values but there are {expected} labels"
                )
            }
        }
    }
}

impl std::error::Error for ChartError {}

/// A chart, built step by step and rendered with [`Chart::to_svg`].
///
/// ```
/// use atlas_chart::Chart;
/// let svg = Chart::new()
///     .title("Monthly revenue")
///     .labels(["Jan", "Feb", "Mar"])
///     .bar("2025", [12.0, 18.5, 21.0])
///     .bar("2026", [15.0, 22.0, 27.5])
///     .to_svg()
///     .unwrap();
/// assert!(svg.starts_with("<svg"));
/// ```
#[derive(Debug, Clone)]
pub struct Chart {
    title: Option<String>,
    subtitle: Option<String>,
    x_label: Option<String>,
    y_label: Option<String>,
    width: u32,
    height: u32,
    theme: Theme,
    labels: Vec<String>,
    series: Vec<Series>,
    points: Vec<PointSet>,
    candles: Vec<Candle>,
    include_zero: Option<bool>,
    target: Option<f64>,
}

impl Default for Chart {
    fn default() -> Self {
        Chart::new()
    }
}

impl Chart {
    pub fn new() -> Chart {
        Chart {
            title: None,
            subtitle: None,
            x_label: None,
            y_label: None,
            width: 960,
            height: 540,
            theme: Theme::dark(),
            labels: Vec::new(),
            series: Vec::new(),
            points: Vec::new(),
            candles: Vec::new(),
            include_zero: None,
            target: None,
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

    pub fn x_label(mut self, label: impl Into<String>) -> Self {
        self.x_label = Some(label.into());
        self
    }

    pub fn y_label(mut self, label: impl Into<String>) -> Self {
        self.y_label = Some(label.into());
        self
    }

    /// Size in pixels (default 960 × 540).
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width.max(240);
        self.height = height.max(160);
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Category labels along the x axis (dates, months, names…).
    pub fn labels<I, S>(mut self, labels: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Forces the y axis to include (or not include) zero.
    /// By default bars and areas include zero and lines don't.
    pub fn include_zero(mut self, yes: bool) -> Self {
        self.include_zero = Some(yes);
        self
    }

    /// A dashed horizontal line, for a goal or a limit.
    pub fn target(mut self, value: f64) -> Self {
        self.target = Some(value).filter(|v| v.is_finite());
        self
    }

    fn push(mut self, name: impl Into<String>, values: impl IntoIterator<Item = f64>, mark: Mark) -> Self {
        self.series.push(Series {
            name: name.into(),
            values: values.into_iter().collect(),
            mark,
        });
        self
    }

    /// A line series. Use `f64::NAN` for missing values; the line breaks there.
    pub fn line(self, name: impl Into<String>, values: impl IntoIterator<Item = f64>) -> Self {
        self.push(name, values, Mark::Line)
    }

    /// A filled area series.
    pub fn area(self, name: impl Into<String>, values: impl IntoIterator<Item = f64>) -> Self {
        self.push(name, values, Mark::Area)
    }

    /// A bar series. Several bar series are grouped side by side.
    pub fn bar(self, name: impl Into<String>, values: impl IntoIterator<Item = f64>) -> Self {
        self.push(name, values, Mark::Bar)
    }

    /// A set of scatter points with numeric x and y.
    pub fn scatter(mut self, name: impl Into<String>, points: impl IntoIterator<Item = (f64, f64)>) -> Self {
        self.points.push(PointSet {
            name: name.into(),
            points: points.into_iter().collect(),
        });
        self
    }

    /// Open-high-low-close candles, one per label.
    pub fn candles(mut self, candles: impl IntoIterator<Item = Candle>) -> Self {
        self.candles = candles.into_iter().collect();
        self
    }

    /// Renders the chart as a standalone SVG document.
    pub fn to_svg(&self) -> Result<String, ChartError> {
        let scatter = !self.points.is_empty();
        let categorical = !self.series.is_empty() || !self.candles.is_empty();
        if scatter && categorical {
            return Err(ChartError::MixedAxes);
        }
        if !scatter && !categorical {
            return Err(ChartError::NoData);
        }
        if scatter && self.points.len() > 3 {
            return Err(ChartError::TooManySeries {
                max: 3,
                got: self.points.len(),
                hint: "split them into separate charts",
            });
        }
        if self.series.len() > 8 {
            return Err(ChartError::TooManySeries {
                max: 8,
                got: self.series.len(),
                hint: "group the smallest into an \"Other\" series or use separate charts",
            });
        }
        Renderer::new(self).render(scatter)
    }
}

// ---------------------------------------------------------------------------

pub(crate) fn esc(s: &str) -> String {
    // XML cannot hold most control characters, not even as entities.
    s.chars()
        .filter(|&c| matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Pixel coordinate with at most one decimal.
pub(crate) fn px(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{}", r as i64)
    } else {
        format!("{r:.1}")
    }
}

/// A value for tooltips and descriptions.
pub(crate) fn value(v: f64) -> String {
    if !v.is_finite() {
        return "–".into();
    }
    if v.abs() >= 10_000.0 {
        // The cut-offs sit just under a round million and billion, so that
        // nothing is written as "1000k".
        let (unit, suffix) = if v.abs() >= 999_995_000.0 {
            (1e9, "B")
        } else if v.abs() >= 999_995.0 {
            (1e6, "M")
        } else {
            (1e3, "k")
        };
        return trim_zeros(&format!("{:.2}", v / unit)) + suffix;
    }
    // Small numbers need more decimals: a rate of 0.004 is not 0, and
    // exchange rates differ in the fourth place.
    let decimals = if v == 0.0 || v.abs() >= 10.0 {
        2
    } else {
        (4 - v.abs().log10().floor() as i32).min(12) as usize
    };
    trim_zeros(&format!("{v:.decimals$}"))
}

fn trim_zeros(s: &str) -> String {
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    };
    if s == "-0" { "0" } else { s }.to_string()
}

/// Rough text width for layout (no font metrics in a pure-SVG renderer).
pub(crate) fn text_width(s: &str, size: f64) -> f64 {
    s.chars()
        .map(|c| match c {
            '0'..='9' | '.' => 0.56,
            // Accents written as separate marks, joiners and variant selectors.
            '\u{300}'..='\u{36f}' | '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}' => 0.0,
            // Chinese, Japanese, Korean, full-width forms and emoji fill a
            // whole square, nearly twice as wide as a Latin letter.
            '\u{1100}'..='\u{115f}'
            | '\u{2e80}'..='\u{a4cf}'
            | '\u{ac00}'..='\u{d7a3}'
            | '\u{f900}'..='\u{faff}'
            | '\u{fe30}'..='\u{fe4f}'
            | '\u{ff00}'..='\u{ff60}'
            | '\u{ffe0}'..='\u{ffe6}'
            | '\u{1f300}'..='\u{1faff}'
            | '\u{20000}'..='\u{3fffd}' => 1.0,
            _ => 0.58,
        })
        .sum::<f64>()
        * size
}

/// Cuts text to fit `max_w`, taking the middle out: web addresses and file names
/// that share a long start still differ at their end.
pub(crate) fn squeeze(s: &str, max_w: f64, size: f64) -> String {
    if text_width(s, size) <= max_w {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let (mut head, mut tail) = (0, 0);
    let mut used = text_width("…", size);
    while head + tail < chars.len() {
        let next = if head <= tail {
            chars[head]
        } else {
            chars[chars.len() - 1 - tail]
        };
        used += text_width(&next.to_string(), size);
        if used > max_w {
            break;
        }
        if head <= tail {
            head += 1;
        } else {
            tail += 1;
        }
    }
    let start: String = chars[..head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{start}…{end}")
}

struct Renderer<'a> {
    c: &'a Chart,
    t: &'a Theme,
    out: String,
    labels: Vec<String>,
    n: usize,
}

struct Plot {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl<'a> Renderer<'a> {
    fn new(c: &'a Chart) -> Self {
        Renderer {
            c,
            t: &c.theme,
            out: String::new(),
            labels: Vec::new(),
            n: 0,
        }
    }

    fn color(&self, i: usize) -> &str {
        &self.t.series[i % self.t.series.len()]
    }

    fn legend_items(&self) -> Vec<(String, String, &'static str)> {
        let mut items = Vec::new();
        for (i, s) in self.c.series.iter().enumerate() {
            let shape = match s.mark {
                Mark::Line => "line",
                _ => "square",
            };
            items.push((s.name.clone(), self.color(i).to_string(), shape));
        }
        for (i, p) in self.c.points.iter().enumerate() {
            items.push((p.name.clone(), self.color(i).to_string(), "dot"));
        }
        if items.len() < 2 && self.c.candles.is_empty() {
            return Vec::new(); // one series needs no legend
        }
        if !self.direct_label_series().is_empty() {
            return Vec::new(); // lines are named at their ends instead
        }
        if !self.c.candles.is_empty() {
            items.push(("Close above open".into(), self.t.up.clone(), "hollow"));
            items.push(("Close below open".into(), self.t.down.clone(), "square"));
        }
        items
    }

    fn render(mut self, scatter: bool) -> Result<String, ChartError> {
        let c = self.c;
        let (w, h) = (c.width as f64, c.height as f64);

        // Categories
        if !scatter {
            let longest = c
                .series
                .iter()
                .map(|s| s.values.len())
                .max()
                .unwrap_or(0)
                .max(c.candles.len());
            self.n = if c.labels.is_empty() {
                longest
            } else {
                c.labels.len()
            };
            if self.n == 0 {
                return Err(ChartError::NoData);
            }
            self.labels = if c.labels.is_empty() {
                (1..=self.n).map(|i| i.to_string()).collect()
            } else {
                c.labels.clone()
            };
            for s in &c.series {
                if s.values.len() != self.n {
                    return Err(ChartError::LengthMismatch {
                        series: s.name.clone(),
                        expected: self.n,
                        got: s.values.len(),
                    });
                }
            }
            if !c.candles.is_empty() && c.candles.len() != self.n {
                return Err(ChartError::LengthMismatch {
                    series: "candles".into(),
                    expected: self.n,
                    got: c.candles.len(),
                });
            }
        }

        // Y range
        let mut ys: Vec<f64> = c.series.iter().flat_map(|s| s.values.iter().copied()).collect();
        ys.extend(c.candles.iter().flat_map(|k| [k.low, k.high]));
        ys.extend(c.points.iter().flat_map(|p| p.points.iter().map(|q| q.1)));
        ys.retain(|v| v.is_finite());
        if ys.is_empty() {
            return Err(ChartError::NoData);
        }
        ys.extend(c.target);
        let mut ymin = ys.iter().copied().fold(f64::INFINITY, f64::min);
        let mut ymax = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let wants_zero = c
            .include_zero
            .unwrap_or(c.series.iter().any(|s| s.mark != Mark::Line));
        if wants_zero {
            ymin = ymin.min(0.0);
            ymax = ymax.max(0.0);
        }
        let y_target = ((h - 140.0) / 70.0).round().clamp(3.0, 8.0) as usize;
        let yt = Ticks::new(ymin, ymax, y_target);

        // X range for scatter
        let xt = if scatter {
            let xs: Vec<f64> = c
                .points
                .iter()
                .flat_map(|p| p.points.iter().map(|q| q.0))
                .filter(|v| v.is_finite())
                .collect();
            if xs.is_empty() {
                return Err(ChartError::NoData);
            }
            let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            Some(Ticks::new(
                lo,
                hi,
                ((w - 160.0) / 110.0).round().clamp(3.0, 10.0) as usize,
            ))
        } else {
            None
        };

        // Layout
        let legend = self.legend_items();
        let direct = self.direct_label_series();
        let mut top = 28.0;
        if c.title.is_some() {
            top += 26.0;
        }
        if c.subtitle.is_some() {
            top += 20.0;
        }
        if !legend.is_empty() {
            top += 28.0 + 20.0 * (legend_rows(&legend, w).last().map_or(0, |p| p.1)) as f64;
        }
        top += 8.0;
        let ytick_w = yt
            .values
            .iter()
            .map(|v| text_width(&yt.label(*v), 12.0))
            .fold(0.0, f64::max);
        let left = 24.0 + ytick_w + 10.0 + if c.y_label.is_some() { 22.0 } else { 0.0 };
        let direct_w = direct
            .iter()
            .map(|&i| text_width(&c.series[i].name, 12.0))
            .fold(0.0, f64::max);
        let right = w - 24.0 - if direct_w > 0.0 { direct_w + 14.0 } else { 0.0 };
        let bottom = h - 36.0 - if c.x_label.is_some() { 22.0 } else { 0.0 };
        let plot = Plot {
            left,
            right,
            top,
            bottom,
        };

        let ys_map = Linear {
            d0: yt.min,
            d1: yt.max,
            r0: plot.bottom,
            r1: plot.top,
        };

        // Document
        let title_text = c.title.clone().unwrap_or_else(|| "Chart".into());
        let _ = write!(
            self.out,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-labelledby="chart-title chart-desc" font-family="{font}">"#,
            w = c.width,
            h = c.height,
            font = esc(&self.t.font)
        );
        let _ = write!(
            self.out,
            r#"<title id="chart-title">{}</title><desc id="chart-desc">{}</desc>"#,
            esc(&title_text),
            esc(&self.describe(&yt))
        );
        let _ = write!(
            self.out,
            r#"<rect width="100%" height="100%" rx="14" fill="{}"/>"#,
            self.t.background
        );

        // Title block
        let mut y = 28.0;
        if let Some(title) = &c.title {
            y += 14.0;
            let _ = write!(
                self.out,
                r#"<text x="24" y="{}" font-size="18" font-weight="650" fill="{}">{}</text>"#,
                px(y),
                self.t.text,
                esc(title)
            );
            y += 12.0;
        }
        if let Some(sub) = &c.subtitle {
            y += 14.0;
            let _ = write!(
                self.out,
                r#"<text x="24" y="{}" font-size="13" fill="{}">{}</text>"#,
                px(y),
                self.t.muted,
                esc(sub)
            );
            y += 6.0;
        }
        if !legend.is_empty() {
            self.legend(&legend, y + 18.0);
        }

        // Grid + y axis
        let _ = write!(self.out, r#"<g font-size="12" fill="{}">"#, self.t.muted);
        for v in &yt.values {
            let yy = ys_map.map(*v);
            let _ = write!(
                self.out,
                r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke="{}" stroke-width="1"/>"#,
                px(plot.left),
                px(plot.right),
                px(yy),
                px(yy),
                self.t.grid
            );
            let _ = write!(
                self.out,
                r#"<text x="{}" y="{}" text-anchor="end" dominant-baseline="middle">{}</text>"#,
                px(plot.left - 10.0),
                px(yy),
                esc(&yt.label(*v))
            );
        }
        if let Some(label) = &c.y_label {
            let cy = (plot.top + plot.bottom) / 2.0;
            let _ = write!(
                self.out,
                r#"<text x="22" y="{}" text-anchor="middle" transform="rotate(-90 22 {})">{}</text>"#,
                px(cy),
                px(cy),
                esc(label)
            );
        }
        if let Some(label) = &c.x_label {
            let _ = write!(
                self.out,
                r#"<text x="{}" y="{}" text-anchor="middle">{}</text>"#,
                px((plot.left + plot.right) / 2.0),
                px(h - 16.0),
                esc(label)
            );
        }

        // Baseline at zero when it's in range, else the bottom.
        let base_v = if yt.min <= 0.0 && yt.max >= 0.0 {
            0.0
        } else {
            yt.min
        };
        let base_y = ys_map.map(base_v);

        if let Some(xt) = &xt {
            let xs_map = Linear {
                d0: xt.min,
                d1: xt.max,
                r0: plot.left,
                r1: plot.right,
            };
            for v in &xt.values {
                let xx = xs_map.map(*v);
                let _ = write!(
                    self.out,
                    r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke="{}" stroke-width="1"/><text x="{}" y="{}" text-anchor="middle">{}</text>"#,
                    px(xx),
                    px(xx),
                    px(plot.top),
                    px(plot.bottom),
                    self.t.grid,
                    px(xx),
                    px(plot.bottom + 22.0),
                    esc(&xt.label(*v))
                );
            }
            self.out.push_str("</g>");
            self.axis_line(&plot, plot.bottom);
            self.draw_scatter(&xs_map, &ys_map);
        } else {
            self.x_labels(&plot);
            self.out.push_str("</g>");
            self.axis_line(&plot, base_y);
            self.draw_bars(&plot, &ys_map, base_y);
            self.draw_areas_and_lines(&plot, &ys_map, base_y);
            self.draw_candles(&plot, &ys_map);
            self.direct_labels(&plot, &ys_map, &direct);
        }

        if let Some(target) = c.target {
            let yy = px(ys_map.map(target));
            let _ = write!(
                self.out,
                r#"<line class="target" x1="{}" x2="{}" y1="{yy}" y2="{yy}" stroke="{}" stroke-width="1.5" stroke-dasharray="6 4"><title>Target: {}</title></line>"#,
                px(plot.left),
                px(plot.right),
                self.t.muted,
                value(target)
            );
        }

        self.out.push_str("</svg>\n");
        Ok(self.out)
    }

    fn band(&self, plot: &Plot) -> f64 {
        (plot.right - plot.left) / self.n as f64
    }

    fn cx(&self, plot: &Plot, i: usize) -> f64 {
        plot.left + self.band(plot) * (i as f64 + 0.5)
    }

    fn x_labels(&mut self, plot: &Plot) {
        // A very long label is shortened, so that at least three can be shown.
        let room = (plot.right - plot.left) / self.n.clamp(1, 3) as f64 - 16.0;
        let widest = self
            .labels
            .iter()
            .map(|l| text_width(l, 12.0).min(room))
            .fold(0.0, f64::max)
            + 16.0;
        let fit = ((plot.right - plot.left) / widest).floor().max(1.0) as usize;
        let step = self.n.div_ceil(fit).max(1);
        for i in (0..self.n).step_by(step) {
            let x = self.cx(plot, i);
            let shown = squeeze(&self.labels[i], room, 12.0);
            // The outer labels are moved in rather than run off the picture.
            let half = text_width(&shown, 12.0) / 2.0;
            let x = x.min(self.c.width as f64 - 4.0 - half).max(half + 4.0);
            let label = esc(&shown);
            let _ = write!(
                self.out,
                r#"<text x="{}" y="{}" text-anchor="middle">{}</text>"#,
                px(x),
                px(plot.bottom + 22.0),
                label
            );
        }
    }

    fn axis_line(&mut self, plot: &Plot, y: f64) {
        let _ = write!(
            self.out,
            r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke="{}" stroke-width="1"/>"#,
            px(plot.left),
            px(plot.right),
            px(y),
            px(y),
            self.t.axis
        );
    }

    fn legend(&mut self, items: &[(String, String, &'static str)], y: f64) {
        let places = legend_rows(items, self.c.width as f64);
        let _ = write!(self.out, r#"<g font-size="12" fill="{}">"#, self.t.text);
        for ((name, color, shape), (x, row)) in items.iter().zip(places) {
            let y = y + 20.0 * row as f64;
            match *shape {
                "line" => {
                    let _ = write!(
                        self.out,
                        r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke="{color}" stroke-width="2.5" stroke-linecap="round"/>"#,
                        px(x),
                        px(x + 14.0),
                        px(y - 4.0),
                        px(y - 4.0)
                    );
                }
                "dot" => {
                    let _ = write!(
                        self.out,
                        r#"<circle cx="{}" cy="{}" r="4.5" fill="{color}"/>"#,
                        px(x + 7.0),
                        px(y - 4.0)
                    );
                }
                "hollow" => {
                    let _ = write!(
                        self.out,
                        r#"<rect x="{}" y="{}" width="10" height="10" rx="2" fill="none" stroke="{color}" stroke-width="1.5"/>"#,
                        px(x + 2.0),
                        px(y - 9.0)
                    );
                }
                _ => {
                    let _ = write!(
                        self.out,
                        r#"<rect x="{}" y="{}" width="11" height="11" rx="2.5" fill="{color}"/>"#,
                        px(x + 1.5),
                        px(y - 9.5)
                    );
                }
            }
            let _ = write!(
                self.out,
                r#"<text x="{}" y="{}">{}</text>"#,
                px(x + 20.0),
                px(y),
                esc(name)
            );
        }
        self.out.push_str("</g>");
    }

    fn draw_bars(&mut self, plot: &Plot, ys: &Linear, base_y: f64) {
        let bars: Vec<usize> = self
            .c
            .series
            .iter()
            .enumerate()
            .filter(|(_, s)| s.mark == Mark::Bar)
            .map(|(i, _)| i)
            .collect();
        if bars.is_empty() {
            return;
        }
        let band = self.band(plot);
        let gap = 2.0;
        let group = band * if bars.len() == 1 { 0.62 } else { 0.78 };
        let bw = ((group - gap * (bars.len() as f64 - 1.0)) / bars.len() as f64).max(1.0);
        for (slot, &si) in bars.iter().enumerate() {
            let color = self.color(si).to_string();
            let s = &self.c.series[si];
            let _ = write!(self.out, r#"<g fill="{color}">"#);
            for (i, v) in s.values.iter().enumerate() {
                if !v.is_finite() {
                    continue;
                }
                let x = self.cx(plot, i) - group / 2.0 + slot as f64 * (bw + gap);
                let y = ys.map(*v);
                let path = rounded_bar(x, bw, base_y, y);
                let _ = write!(
                    self.out,
                    r#"<path d="{path}"><title>{}: {} {}</title></path>"#,
                    esc(&self.labels[i]),
                    esc(&s.name),
                    value(*v)
                );
            }
            self.out.push_str("</g>");
        }
    }

    fn draw_areas_and_lines(&mut self, plot: &Plot, ys: &Linear, base_y: f64) {
        let show_points = self.n <= 30;
        for (si, s) in self.c.series.iter().enumerate() {
            if s.mark == Mark::Bar {
                continue;
            }
            let color = self.color(si).to_string();
            let segments = self.segments(plot, ys, &s.values);
            if s.mark == Mark::Area {
                for seg in &segments {
                    let mut d = format!("M{} {}", px(seg[0].0), px(base_y));
                    for (x, y) in seg {
                        d.push_str(&format!(" L{} {}", px(*x), px(*y)));
                    }
                    d.push_str(&format!(" L{} {} Z", px(seg[seg.len() - 1].0), px(base_y)));
                    let _ = write!(self.out, r#"<path d="{d}" fill="{color}" fill-opacity="0.16"/>"#);
                }
            }
            for seg in &segments {
                let d: Vec<String> = seg
                    .iter()
                    .enumerate()
                    .map(|(k, (x, y))| format!("{}{} {}", if k == 0 { "M" } else { "L" }, px(*x), px(*y)))
                    .collect();
                let _ = write!(
                    self.out,
                    r#"<path d="{}" fill="none" stroke="{color}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>"#,
                    d.join(" ")
                );
            }
            // Hover targets (and visible markers for short series).
            let _ = write!(self.out, "<g>");
            for (i, v) in s.values.iter().enumerate() {
                if !v.is_finite() {
                    continue;
                }
                let (x, y) = (self.cx(plot, i), ys.map(*v));
                let visible = show_points || seg_is_single(&segments, x);
                let (r, fill, stroke) = if visible {
                    ("4", color.as_str(), self.t.background.as_str())
                } else {
                    ("6", "transparent", "none")
                };
                let _ = write!(
                    self.out,
                    r#"<circle cx="{}" cy="{}" r="{r}" fill="{fill}" stroke="{stroke}" stroke-width="2"><title>{}: {} {}</title></circle>"#,
                    px(x),
                    px(y),
                    esc(&self.labels[i]),
                    esc(&s.name),
                    value(*v)
                );
            }
            self.out.push_str("</g>");
        }
    }

    /// Splits a series into runs of finite values.
    fn segments(&self, plot: &Plot, ys: &Linear, values: &[f64]) -> Vec<Vec<(f64, f64)>> {
        let mut out = Vec::new();
        let mut cur = Vec::new();
        for (i, v) in values.iter().enumerate() {
            if v.is_finite() {
                cur.push((self.cx(plot, i), ys.map(*v)));
            } else if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    }

    fn draw_candles(&mut self, plot: &Plot, ys: &Linear) {
        if self.c.candles.is_empty() {
            return;
        }
        let band = self.band(plot);
        let body = (band * 0.62).max(1.0);
        for (i, k) in self.c.candles.iter().enumerate() {
            if ![k.open, k.high, k.low, k.close].iter().all(|v| v.is_finite()) {
                continue;
            }
            let up = k.close >= k.open;
            let color = if up { &self.t.up } else { &self.t.down };
            let x = self.cx(plot, i);
            let top = ys.map(k.open.max(k.close));
            let bot = ys.map(k.open.min(k.close));
            let tip = format!(
                "{}: open {}, high {}, low {}, close {}",
                self.labels[i],
                value(k.open),
                value(k.high),
                value(k.low),
                value(k.close)
            );
            let _ = write!(self.out, r#"<g><title>{}</title>"#, esc(&tip));
            let _ = write!(
                self.out,
                r#"<line x1="{}" x2="{}" y1="{}" y2="{}" stroke="{color}" stroke-width="1.5"/>"#,
                px(x),
                px(x),
                px(ys.map(k.high)),
                px(ys.map(k.low))
            );
            if band >= 4.0 {
                let fill = if up {
                    self.t.background.as_str()
                } else {
                    color.as_str()
                };
                let _ = write!(
                    self.out,
                    r#"<rect x="{}" y="{}" width="{}" height="{}" rx="1.5" fill="{fill}" stroke="{color}" stroke-width="1.5"/>"#,
                    px(x - body / 2.0),
                    px(top),
                    px(body),
                    px((bot - top).max(1.0))
                );
            }
            self.out.push_str("</g>");
        }
    }

    fn draw_scatter(&mut self, xs: &Linear, ys: &Linear) {
        for (si, p) in self.c.points.iter().enumerate() {
            let color = self.color(si).to_string();
            let _ = write!(
                self.out,
                r#"<g fill="{color}" fill-opacity="0.85" stroke="{}" stroke-width="2">"#,
                self.t.background
            );
            for (x, y) in &p.points {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let _ = write!(
                    self.out,
                    r#"<circle cx="{}" cy="{}" r="4.5"><title>{}: {}, {}</title></circle>"#,
                    px(xs.map(*x)),
                    px(ys.map(*y)),
                    esc(&p.name),
                    value(*x),
                    value(*y)
                );
            }
            self.out.push_str("</g>");
        }
    }

    /// Line and area series named at their right end (up to four of them).
    fn direct_label_series(&self) -> Vec<usize> {
        let lines: Vec<usize> = self
            .c
            .series
            .iter()
            .enumerate()
            .filter(|(_, s)| s.mark != Mark::Bar)
            .map(|(i, _)| i)
            .collect();
        if lines.len() >= 2 && lines.len() <= 4 && self.c.series.len() == lines.len() {
            lines
        } else {
            Vec::new()
        }
    }

    fn direct_labels(&mut self, plot: &Plot, ys: &Linear, which: &[usize]) {
        let mut labels: Vec<(f64, usize)> = Vec::new();
        for &si in which {
            let s = &self.c.series[si];
            if let Some((_, v)) = s.values.iter().enumerate().rev().find(|(_, v)| v.is_finite()) {
                labels.push((ys.map(*v), si));
            }
        }
        labels.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        // Push labels apart so they never overlap: down first, then back up
        // from the bottom so that none is pushed off the plot.
        for i in 1..labels.len() {
            labels[i].0 = labels[i].0.max(labels[i - 1].0 + 15.0);
        }
        let mut lowest = plot.bottom;
        for label in labels.iter_mut().rev() {
            label.0 = label.0.min(lowest);
            lowest = label.0 - 15.0;
        }
        let _ = write!(self.out, r#"<g font-size="12" fill="{}">"#, self.t.text);
        for (y, si) in labels {
            let _ = write!(
                self.out,
                r#"<text x="{}" y="{}" dominant-baseline="middle">{}</text>"#,
                px(plot.right + 10.0),
                px(y),
                esc(&self.c.series[si].name)
            );
        }
        self.out.push_str("</g>");
    }

    fn describe(&self, yt: &Ticks) -> String {
        let c = self.c;
        let kind = if !c.points.is_empty() {
            "Scatter chart"
        } else if !c.candles.is_empty() {
            "Candlestick chart"
        } else if c.series.iter().all(|s| s.mark == Mark::Bar) {
            "Bar chart"
        } else if c.series.iter().all(|s| s.mark == Mark::Area) {
            "Area chart"
        } else {
            "Line chart"
        };
        let mut d = String::from(kind);
        if !self.labels.is_empty() {
            let _ = write!(
                d,
                " from {} to {}",
                self.labels[0],
                self.labels[self.labels.len() - 1]
            );
        }
        d.push('.');
        for s in &c.series {
            let fin: Vec<f64> = s.values.iter().copied().filter(|v| v.is_finite()).collect();
            if fin.is_empty() {
                continue;
            }
            let lo = fin.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = fin.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let _ = write!(d, " {} ranges from {} to {}.", s.name, value(lo), value(hi));
        }
        for p in &c.points {
            let _ = write!(d, " {}: {} points.", p.name, p.points.len());
        }
        let _ = write!(d, " Y axis from {} to {}.", yt.label(yt.min), yt.label(yt.max));
        d
    }
}

/// Where each legend item starts: its x position and its row, wrapping
/// before an item would run off a chart `width` pixels wide.
fn legend_rows(items: &[(String, String, &'static str)], width: f64) -> Vec<(f64, usize)> {
    let (mut x, mut row) = (24.0, 0);
    items
        .iter()
        .map(|(name, _, _)| {
            let w = 20.0 + text_width(name, 12.0);
            if x > 24.0 && x + w > width - 24.0 {
                x = 24.0;
                row += 1;
            }
            let at = (x, row);
            x += w + 18.0;
            at
        })
        .collect()
}

fn seg_is_single(segments: &[Vec<(f64, f64)>], x: f64) -> bool {
    segments.iter().any(|s| s.len() == 1 && (s[0].0 - x).abs() < 0.01)
}

/// A bar anchored on the baseline with 4px rounded corners at its data end.
fn rounded_bar(x: f64, w: f64, base: f64, y: f64) -> String {
    let h = (base - y).abs();
    let r = 4.0f64.min(w / 2.0).min(h);
    let (x0, x1) = (x, x + w);
    if y <= base {
        // grows upward
        format!(
            "M{} {} V{} Q{} {} {} {} H{} Q{} {} {} {} V{} Z",
            px(x0),
            px(base),
            px(y + r),
            px(x0),
            px(y),
            px(x0 + r),
            px(y),
            px(x1 - r),
            px(x1),
            px(y),
            px(x1),
            px(y + r),
            px(base)
        )
    } else {
        // grows downward (negative values)
        format!(
            "M{} {} V{} Q{} {} {} {} H{} Q{} {} {} {} V{} Z",
            px(x0),
            px(base),
            px(y - r),
            px(x0),
            px(y),
            px(x0 + r),
            px(y),
            px(x1 - r),
            px(x1),
            px(y),
            px(x1),
            px(y - r),
            px(base)
        )
    }
}
