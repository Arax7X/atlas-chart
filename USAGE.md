# atlas-chart

**Clean, accessible SVG charts with no dependencies, from Rust or straight from a CSV file: line, area, grouped bar, horizontal bar, scatter, candlestick and sparklines.**

## Why

- **Zero dependencies.** The whole renderer is plain Rust that writes SVG text. SVGs stay sharp at any size and drop straight into READMEs, docs, dashboards and emails.
- **Readable by default.** Axis ticks land on round numbers (0, 20, 40…), large values are written compactly (`20k`, `2.5M`), thin marks, quiet gridlines, and lines are labeled at their ends instead of making you match colors to a legend.
- **Colorblind-safe.** The series colors are a validated palette in a fixed order, checked for color-vision deficiency, contrast and lightness on both themes. Charts refuse more series than can be told apart (8, or 3 for scatter) instead of quietly reusing colors.
- **Accessible.** Every chart is an `img` with a title and a generated text description of its data. Every bar, point and candle has a hover tooltip.
- **Candlesticks for market data.** Rising candles are hollow and falling ones filled, so direction never depends on color alone.
- **Forgiving CSV input.** Comma, semicolon or tab separated (detected automatically), quoted fields, `$1,234.50`, `12%`, and blank cells, which show up as gaps.

## Install

```bash
cargo install --git https://github.com/Arax7X/atlas-chart
```

Or download a prebuilt binary for Linux, macOS or Windows from [Releases](https://github.com/Arax7X/atlas-chart/releases).

## CLI

```bash
atlas-chart line   prices.csv  -x date -y close -o close.svg --title "Close price"
atlas-chart bar    revenue.csv --theme light -o revenue.svg
atlas-chart candle prices.csv  -x date -o candles.svg
atlas-chart scatter latency.csv -x payload_kb -y EU,US -o latency.svg
atlas-chart hbar   pages.csv   -x page -y visits --sort desc --top 10 -o top-pages.svg
atlas-chart spark  prices.csv  -y close -o trend.svg
cat data.csv | atlas-chart area - > area.svg
```

| Option | Meaning |
| --- | --- |
| `-x COLUMN` | x column, by name or number (default: the first column) |
| `-y COL,COL` | y columns (default: every other numeric column) |
| `-o FILE` | output file (default: standard output) |
| `--title`, `--subtitle`, `--x-label`, `--y-label` | text |
| `--theme dark\|light` | color theme (default: dark) |
| `--size WxH` | size in pixels (default: 960x540) |
| `--zero`, `--no-zero` | force the y axis to include zero, or not |
| `--cumulative` | line, area, bar: show the running total |
| `--average N` | line, area: moving average of the last N rows |
| `--ohlc O,H,L,C` | candle columns (default: open,high,low,close) |
| `--sort desc\|asc`, `--top N` | horizontal bars: sort, and keep the first N |
| `--bg` | sparklines: paint the theme background (default: transparent, so it fits light and dark pages) |

Exit codes: `0` success, `1` file error, `2` bad arguments or data. Errors say which row and column is wrong.

## Library

```toml
[dependencies]
atlas-chart = { git = "https://github.com/Arax7X/atlas-chart" }
```

```rust
use atlas_chart::{Candle, Chart, Theme};

let svg = Chart::new()
    .title("Monthly revenue")
    .subtitle("USD")
    .theme(Theme::light())
    .labels(["Jan", "Feb", "Mar", "Apr"])
    .bar("2025", [42_000.0, 45_500.0, 48_900.0, 52_100.0])
    .bar("2026", [49_000.0, 53_000.0, 60_200.0, 59_800.0])
    .to_svg()?;
std::fs::write("revenue.svg", svg)?;
```

For rankings, use `BarList::new().item("label", value).order(Order::Descending).top(10)`. For a tiny trend, use `Sparkline::new(values)`, which is 160×40 and transparent by default.

Use `.line()`, `.area()` and `.bar()` with category labels, `.scatter()` with `(x, y)` points, or `.candles()` with `Candle { open, high, low, close }`. Pass `f64::NAN` for a missing value, and the line breaks there. Rendering returns a `ChartError` that explains what's wrong (mismatched lengths, too many series, mixed chart kinds) rather than drawing something misleading.

## Development

```bash
cargo test                                   # unit, integration, CLI and doc tests
cargo clippy --all-targets -- -D warnings
```

CI runs on Linux, macOS and Windows and fails if the gallery is out of date. Publishing a release on GitHub builds binaries for all three and attaches them automatically.

## License

[MIT](LICENSE) © 2026 [Arax7X](https://github.com/Arax7X)

## Goals and European numbers

`--target 100` draws a dashed goal line. Numbers such as `12,50` and `1.234,50` are read as decimals. When one column has decimal commas, a column such as `1.250` in the same file is read as 1250.

## Adding up rows

```sh
atlas-chart hbar visits.csv -x page -y visits --sum --sort desc --top 10
```

`--sum` works the same way for `line`, `area` and `bar` charts: one point per x value, adding up every y column. This turns an export with one row per sale into a chart per day or month.

## Average line

`--target avg` draws the dashed line at the average of the plotted columns, for line, area, bar and scatter charts.

## Dates

Rows dated `2026-01-31` that come newest first (common in bank and stock exports) are drawn oldest to newest.
