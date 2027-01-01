/// `println!`, except that a reader that stops early, as `head` does, ends the
/// program quietly instead of with a panic.
macro_rules! println {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        if let Err(error) = writeln!(std::io::stdout(), $($arg)*) {
            if error.kind() == std::io::ErrorKind::BrokenPipe {
                std::process::exit(141);
            }
            panic!("failed printing to stdout: {error}");
        }
    }};
}

/// `print!`, except that a reader that stops early, as `head` does, ends the
/// program quietly instead of with a panic.
macro_rules! print {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        if let Err(error) = write!(std::io::stdout(), $($arg)*) {
            if error.kind() == std::io::ErrorKind::BrokenPipe {
                std::process::exit(141);
            }
            panic!("failed printing to stdout: {error}");
        }
    }};
}

use atlas_chart::csv::Table;
use atlas_chart::{BarList, Candle, Chart, Order, Sparkline, Theme};
use std::io::Read;
use std::process::ExitCode;

const HELP: &str = "\
atlas-chart — turn CSV data into clean SVG charts

USAGE
  atlas-chart <KIND> <FILE.csv | -> [OPTIONS]

KINDS
  line     one line per y column
  area     filled areas
  bar      grouped bars
  scatter  numeric x against up to 3 y columns
  candle   open/high/low/close candlesticks
  hbar     horizontal bars: one per row, labeled by -x (great for rankings)
  spark    a tiny trend line with no axes, for tables and READMEs

OPTIONS
  -x COLUMN           x column (name or number; default: the first column)
  -y COL,COL          y columns (default: every other numeric column)
  -o FILE             output file (default: standard output)
  --title TEXT        chart title
  --subtitle TEXT     smaller line under the title
  --x-label TEXT      x axis label
  --y-label TEXT      y axis label
  --theme dark|light  color theme (default: dark)
  --size WxH          size in pixels (default: 960x540)
  --zero / --no-zero  force the y axis to include zero, or not
  --target VALUE      dashed goal or limit line; `avg` draws the average
  --ohlc O,H,L,C      candle columns (default: open,high,low,close)
  --sort desc|asc     hbar: sort the bars (default: file order)
  --top N             hbar: keep the first N bars after sorting
  --sum               line, area, bar, hbar: add up rows that share a label
  --average N         line, area: show the moving average of the last N rows
  --cumulative        line, area, bar: show the running total
  --bg                spark: paint the theme background (default: transparent)

EXAMPLES
  atlas-chart line prices.csv -x date -y close -o close.svg --title \"Close price\"
  atlas-chart bar revenue.csv --theme light -o revenue.svg
  atlas-chart candle btc.csv -x date -o candles.svg
  cat data.csv | atlas-chart scatter - -x latency -y errors > scatter.svg
  atlas-chart hbar pages.csv -x page -y visits --sort desc --top 10 -o top-pages.svg
  atlas-chart spark prices.csv -y close -o trend.svg

EXIT CODES
  0 success   1 can't read or write a file   2 bad arguments or data
";

#[derive(Default)]
struct Opts {
    kind: String,
    file: String,
    x: Option<String>,
    y: Option<String>,
    out: Option<String>,
    title: Option<String>,
    subtitle: Option<String>,
    x_label: Option<String>,
    y_label: Option<String>,
    theme: Option<String>,
    size: Option<(u32, u32)>,
    zero: Option<bool>,
    target: Option<f64>,
    ohlc: Option<String>,
    sort: Option<String>,
    top: Option<usize>,
    bg: bool,
    sum: bool,
    average: Option<usize>,
    cumulative: bool,
}

fn parse_args() -> Result<Option<Opts>, String> {
    let mut o = Opts::default();
    let mut pos = Vec::new();
    let mut it = std::env::args().skip(1);
    let need = |it: &mut std::iter::Skip<std::env::Args>, flag: &str| -> Result<String, String> {
        it.next().ok_or_else(|| format!("{flag} needs a value"))
    };
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" => return Ok(None),
            "-V" | "--version" => {
                println!("atlas-chart {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "-x" => o.x = Some(need(&mut it, "-x")?),
            "-y" => o.y = Some(need(&mut it, "-y")?),
            "-o" | "--out" => o.out = Some(need(&mut it, "-o")?),
            "--title" => o.title = Some(need(&mut it, "--title")?),
            "--subtitle" => o.subtitle = Some(need(&mut it, "--subtitle")?),
            "--x-label" => o.x_label = Some(need(&mut it, "--x-label")?),
            "--y-label" => o.y_label = Some(need(&mut it, "--y-label")?),
            "--theme" => o.theme = Some(need(&mut it, "--theme")?),
            "--ohlc" => o.ohlc = Some(need(&mut it, "--ohlc")?),
            "--sort" => o.sort = Some(need(&mut it, "--sort")?),
            "--top" => {
                let v = need(&mut it, "--top")?;
                o.top = Some(
                    v.parse()
                        .map_err(|_| format!("--top expects a number, got `{v}`"))?,
                );
            }
            "--bg" => o.bg = true,
            "--sum" => o.sum = true,
            "--average" => {
                let v = need(&mut it, "--average")?;
                o.average = Some(
                    v.parse()
                        .ok()
                        .filter(|n| *n > 1)
                        .ok_or_else(|| format!("--average expects a number of 2 or more, got `{v}`"))?,
                );
            }
            "--cumulative" => o.cumulative = true,
            "--target" => {
                let v = need(&mut it, "--target")?;
                if v == "avg" {
                    // NaN stands for "work it out from the data".
                    o.target = Some(f64::NAN);
                    continue;
                }
                o.target = Some(
                    atlas_chart::csv::parse_number(&v)
                        .ok_or_else(|| format!("--target expects a number, got `{v}`"))?,
                );
            }
            "--zero" => o.zero = Some(true),
            "--no-zero" => o.zero = Some(false),
            "--size" => {
                let v = need(&mut it, "--size")?;
                let (w, h) = v
                    .split_once(['x', 'X'])
                    .ok_or("--size expects WxH, for example 1200x600")?;
                o.size = Some((
                    w.parse().map_err(|_| format!("bad width `{w}`"))?,
                    h.parse().map_err(|_| format!("bad height `{h}`"))?,
                ));
            }
            "-" => pos.push(a),
            _ if a.starts_with('-') => return Err(format!("unknown option `{a}`")),
            _ => pos.push(a),
        }
    }
    if pos.is_empty() {
        return Ok(None);
    }
    if pos.len() != 2 {
        return Err("expected a chart kind and a CSV file, for example: atlas-chart line data.csv".into());
    }
    o.kind = pos[0].to_ascii_lowercase();
    o.file = pos[1].clone();
    Ok(Some(o))
}

fn theme_of(o: &Opts) -> Result<Option<Theme>, String> {
    match &o.theme {
        Some(name) => Theme::by_name(name)
            .map(Some)
            .ok_or(format!("unknown theme `{name}` (use dark or light)")),
        None => Ok(None),
    }
}

/// One entry per label, in the order each first appears. Empty cells add nothing.
/// Each value added to those before it. A blank stays a gap and adds nothing.
fn running_total(values: &[f64]) -> Vec<f64> {
    let mut total = 0.0;
    values
        .iter()
        .map(|&v| {
            if v.is_finite() {
                total += v;
                total
            } else {
                v
            }
        })
        .collect()
}

/// The mean of each value and those before it, up to `window` of them. The first
/// rows have no full window and stay empty, as do windows without a number.
fn moving_average(values: &[f64], window: usize) -> Vec<f64> {
    (0..values.len())
        .map(|end| {
            if end + 1 < window {
                return f64::NAN;
            }
            let found: Vec<f64> = values[end + 1 - window..=end]
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .collect();
            if found.is_empty() {
                f64::NAN
            } else {
                found.iter().sum::<f64>() / found.len() as f64
            }
        })
        .collect()
}

fn sum_by_label(items: Vec<(String, f64)>) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for (label, value) in items {
        match out.iter_mut().find(|(known, _)| *known == label) {
            Some((_, total)) if total.is_nan() => *total = value,
            Some((_, total)) if !value.is_nan() => *total += value,
            Some(_) => {}
            None => out.push((label, value)),
        }
    }
    out
}

/// Banks and stock sites often export the newest date first, which would draw
/// time running backwards. Turns such rows around for the charts that read
/// left to right, and says whether it did.
fn oldest_first(o: &Opts, table: &mut Table) -> bool {
    if matches!(o.kind.as_str(), "hbar" | "scatter") {
        return false;
    }
    let column = o.x.as_ref().map_or(Ok(0), |x| table.column(x));
    let Ok(column) = column else {
        return false;
    };
    let dates = table.text(column);
    // Only `2026-01-31` (with or without a time) sorts safely as text.
    let is_date = |d: &String| {
        d.len() >= 10
            && d.bytes().take(10).enumerate().all(|(i, b)| match i {
                4 | 7 => b == b'-',
                _ => b.is_ascii_digit(),
            })
    };
    let backwards =
        dates.iter().all(is_date) && dates.windows(2).all(|w| w[0] >= w[1]) && dates.first() > dates.last();
    if backwards {
        table.rows.reverse();
    }
    backwards
}

/// Refuses options that this kind of chart would otherwise drop without a word,
/// leaving a chart that looks right but isn't what was asked for.
fn check_options(o: &Opts) -> Result<(), String> {
    let kind = o.kind.as_str();
    let special = matches!(kind, "hbar" | "spark" | "sparkline");
    if kind != "hbar" && (o.sort.is_some() || o.top.is_some()) {
        return Err("--sort and --top work with hbar charts only".into());
    }
    if special && o.cumulative {
        return Err("--cumulative works with line, area and bar charts".into());
    }
    if special && o.average.is_some() {
        return Err("--average works with line and area charts".into());
    }
    if special && o.target.is_some() {
        return Err("--target works with line, area, bar, scatter and candle charts".into());
    }
    if o.sum && matches!(kind, "spark" | "sparkline") {
        return Err("--sum works with line, area, bar and hbar charts".into());
    }
    Ok(())
}

/// Renders the kinds that aren't built with `Chart`: hbar and spark.
fn render_special(o: &Opts, table: &Table) -> Result<Option<String>, String> {
    let e = |e: atlas_chart::csv::CsvError| e.to_string();
    let numeric_y = |x_col: Option<usize>| -> Result<usize, String> {
        match &o.y {
            Some(y) => {
                let cols: Vec<&str> = y.split(',').collect();
                if cols.len() != 1 {
                    return Err(format!("{} takes one -y column", o.kind));
                }
                table.column(cols[0]).map_err(e)
            }
            None => table
                .numeric_columns()
                .into_iter()
                .find(|c| Some(*c) != x_col)
                .ok_or_else(|| "no numeric column to plot; pick one with -y".to_string()),
        }
    };
    match o.kind.as_str() {
        "hbar" => {
            let x_col = match &o.x {
                Some(x) => table.column(x).map_err(e)?,
                None => 0,
            };
            let y_col = numeric_y(Some(x_col))?;
            let values = table.numbers(y_col).map_err(e)?;
            let mut items: Vec<(String, f64)> = table.text(x_col).into_iter().zip(values).collect();
            if o.sum {
                items = sum_by_label(items);
            }
            let mut bars = BarList::new().items(items);
            bars = match o.sort.as_deref() {
                None | Some("none") => bars,
                Some("desc") => bars.order(Order::Descending),
                Some("asc") => bars.order(Order::Ascending),
                Some(other) => return Err(format!("--sort expects desc, asc or none, got `{other}`")),
            };
            if let Some(n) = o.top {
                bars = bars.top(n);
            }
            if let Some(t) = &o.title {
                bars = bars.title(t);
            }
            if let Some(t) = &o.subtitle {
                bars = bars.subtitle(t);
            }
            bars = bars.x_label(o.x_label.clone().unwrap_or_else(|| table.headers[y_col].clone()));
            if let Some(theme) = theme_of(o)? {
                bars = bars.theme(theme);
            }
            if let Some((w, _)) = o.size {
                bars = bars.width(w);
            }
            bars.to_svg().map(Some).map_err(|err| err.to_string())
        }
        "spark" | "sparkline" => {
            let y_col = numeric_y(None)?;
            let mut spark = Sparkline::new(table.numbers(y_col).map_err(e)?)
                .label(o.title.clone().unwrap_or_else(|| table.headers[y_col].clone()))
                .background(o.bg);
            if let Some(theme) = theme_of(o)? {
                spark = spark.theme(theme);
            }
            if let Some((w, h)) = o.size {
                spark = spark.size(w, h);
            }
            spark.to_svg().map(Some).map_err(|err| err.to_string())
        }
        _ => Ok(None),
    }
}

fn build(o: &Opts, table: &Table) -> Result<Chart, String> {
    let e = |e: atlas_chart::csv::CsvError| e.to_string();
    let x_col = match &o.x {
        Some(x) => table.column(x).map_err(e)?,
        None => 0,
    };
    let y_cols: Vec<usize> = match &o.y {
        Some(list) => list
            .split(',')
            .map(|c| table.column(c))
            .collect::<Result<_, _>>()
            .map_err(e)?,
        None => table
            .numeric_columns()
            .into_iter()
            .filter(|&c| c != x_col)
            .collect(),
    };

    if o.sum && !matches!(o.kind.as_str(), "line" | "area" | "bar") {
        return Err("--sum works with line, area, bar and hbar charts".into());
    }
    if o.cumulative && !matches!(o.kind.as_str(), "line" | "area" | "bar") {
        return Err("--cumulative works with line, area and bar charts".into());
    }
    if o.average.is_some() && !matches!(o.kind.as_str(), "line" | "area") {
        return Err("--average works with line and area charts".into());
    }
    // With --sum, rows that share an x label become one point.
    let labels = table.text(x_col);
    let series = |c: usize| -> Result<(Vec<String>, Vec<f64>), String> {
        let values = table.numbers(c).map_err(e)?;
        let (names, mut values) = if o.sum {
            sum_by_label(labels.iter().cloned().zip(values).collect())
                .into_iter()
                .unzip()
        } else {
            (labels.clone(), values)
        };
        if o.cumulative {
            values = running_total(&values);
        }
        if let Some(window) = o.average {
            values = moving_average(&values, window);
        }
        Ok((names, values))
    };

    let mut chart = Chart::new();
    if let Some(t) = &o.title {
        chart = chart.title(t);
    }
    if let Some(t) = &o.subtitle {
        chart = chart.subtitle(t);
    }
    if let Some(t) = &o.x_label {
        chart = chart.x_label(t);
    }
    if let Some(t) = &o.y_label {
        chart = chart.y_label(t);
    }
    if let Some(name) = &o.theme {
        chart =
            chart.theme(Theme::by_name(name).ok_or(format!("unknown theme `{name}` (use dark or light)"))?);
    }
    if let Some((w, h)) = o.size {
        chart = chart.size(w, h);
    }
    if let Some(mut target) = o.target {
        if target.is_nan() {
            // Candles come from other columns, so an average of y_cols would mean nothing.
            if o.kind == "candle" {
                return Err("--target avg does not work with candle charts".into());
            }
            let mut values = Vec::new();
            for &c in &y_cols {
                values.extend(series(c)?.1);
            }
            values.retain(|v| v.is_finite());
            if values.is_empty() {
                return Err("--target avg needs at least one number".into());
            }
            target = values.iter().sum::<f64>() / values.len() as f64;
        }
        chart = chart.target(target);
    }
    if let Some(z) = o.zero {
        chart = chart.include_zero(z);
    }

    match o.kind.as_str() {
        "line" | "area" | "bar" => {
            if y_cols.is_empty() {
                return Err("no numeric columns to plot; pick them with -y".into());
            }
            for c in y_cols {
                let name = table.headers[c].clone();
                let (labels, values) = series(c)?;
                chart = chart.labels(labels);
                chart = match o.kind.as_str() {
                    "line" => chart.line(name, values),
                    "area" => chart.area(name, values),
                    _ => chart.bar(name, values),
                };
            }
        }
        "scatter" => {
            let xs = table.numbers(x_col).map_err(e)?;
            if y_cols.is_empty() {
                return Err("no numeric y columns to plot; pick them with -y".into());
            }
            if o.x_label.is_none() {
                chart = chart.x_label(table.headers[x_col].clone());
            }
            for c in y_cols {
                let ys = table.numbers(c).map_err(e)?;
                chart = chart.scatter(table.headers[c].clone(), xs.iter().copied().zip(ys));
            }
        }
        "candle" | "candles" | "candlestick" => {
            let names = o.ohlc.clone().unwrap_or_else(|| "open,high,low,close".into());
            let cols: Vec<usize> = names
                .split(',')
                .map(|c| table.column(c))
                .collect::<Result<_, _>>()
                .map_err(e)?;
            if cols.len() != 4 {
                return Err("--ohlc needs four columns: open,high,low,close".into());
            }
            let v: Vec<Vec<f64>> = cols
                .iter()
                .map(|&c| table.numbers(c))
                .collect::<Result<_, _>>()
                .map_err(e)?;
            let candles = (0..table.rows.len()).map(|i| Candle {
                open: v[0][i],
                high: v[1][i],
                low: v[2][i],
                close: v[3][i],
            });
            chart = chart.labels(table.text(x_col)).candles(candles);
        }
        other => {
            return Err(format!(
                "unknown chart kind `{other}` (use line, area, bar, scatter or candle)"
            ))
        }
    }
    Ok(chart)
}

fn run() -> Result<(), (u8, String)> {
    let Some(o) = parse_args().map_err(|e| (2, e))? else {
        print!("{HELP}");
        return Ok(());
    };
    let text = if o.file == "-" {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| (1, format!("can't read standard input: {e}")))?;
        s
    } else {
        std::fs::read_to_string(&o.file).map_err(|e| (1, format!("can't read {}: {e}", o.file)))?
    };
    check_options(&o).map_err(|e| (2, e))?;
    let mut table = Table::parse(&text).map_err(|e| (2, e.to_string()))?;
    if oldest_first(&o, &mut table) {
        eprintln!("note: the rows were newest first, so they are drawn from oldest to newest");
    }
    let svg = match render_special(&o, &table).map_err(|e| (2, e))? {
        Some(svg) => svg,
        None => build(&o, &table)
            .map_err(|e| (2, e))?
            .to_svg()
            .map_err(|e| (2, e.to_string()))?,
    };
    match &o.out {
        Some(path) => {
            std::fs::write(path, svg).map_err(|e| (1, format!("can't write {path}: {e}")))?;
            eprintln!("wrote {path}");
        }
        None => print!("{svg}"),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, msg)) => {
            eprintln!("error: {msg}");
            ExitCode::from(code)
        }
    }
}
