# atlas-chart

**Clean, accessible SVG charts with no dependencies, from Rust or straight from a CSV file: line, area, grouped bar, horizontal bar, scatter, candlestick and sparklines.**

[![CI](https://github.com/Arax7X/atlas-chart/actions/workflows/ci.yml/badge.svg)](https://github.com/Arax7X/atlas-chart/actions/workflows/ci.yml)
![Dependencies](https://img.shields.io/badge/dependencies-0-7fdcef)
![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-ef6f86)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

<img src="docs/candle.svg" alt="Candlestick chart of 60 trading days of sample price data" width="100%">

| | |
| --- | --- |
| <img src="docs/line.svg" alt="Line chart of weekly active users by platform"> | <img src="docs/bar.svg" alt="Grouped bar chart of monthly revenue for two years"> |
| <img src="docs/scatter.svg" alt="Scatter chart of latency against payload size"> | <img src="docs/area.svg" alt="Area chart of storage used, light theme"> |

<img src="docs/hbar.svg" alt="Horizontal bar chart ranking the top pages by visits" width="100%">

**Sparklines** sit inline in tables and text: close price <img src="docs/spark.svg" alt="Sparkline of the close price" height="20"> · Android users <img src="docs/spark-light.svg" alt="Sparkline of Android users, light theme" height="20">

| Metric | Last 60 days |
| --- | --- |
| Close price | <img src="docs/spark.svg" alt="Close price trend" width="160"> |

<sub>All charts above use generated sample data from [`examples/data`](examples/data) and are rebuilt by CI, so they always match the code.</sub>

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
./scripts/gallery.sh                         # rebuild the README charts
```

CI runs on Linux, macOS and Windows and fails if the gallery is out of date. Publishing a release on GitHub builds binaries for all three and attaches them automatically.

## License

[MIT](LICENSE) © 2026 Anastacia ([Arax7X](https://github.com/Arax7X))
