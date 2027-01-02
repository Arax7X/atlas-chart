# Changelog

## Unreleased

- Swiss grouping such as `1'234.50` and the typographic minus sign `−5` are read.
- Amounts with a currency code, such as `EUR 12,50` or `40 CHF`, are read.
- Spreadsheet accounting amounts such as `$ (1,200)` and `$ -` are read.
- Very long x axis labels are shortened in the middle instead of running off the chart.
- Cutting the output short, as with `| head`, no longer ends in a panic.
- `#N/A` and `NaN` count as missing values, so their column is no longer silently left out.
- Options a chart cannot apply, such as `hbar --cumulative` or `bar --sort`, are refused instead of silently ignored.
- In horizontal bar charts, negative values no longer print over the names.
- Chinese, Japanese, Korean and emoji names get enough room instead of being cut off or overlapping.
- Names at the ends of lines that finish together stay on the chart instead of running off the bottom.
- Add --average for a moving average.
- Add --cumulative for running totals.
- `--sum` also works with line, area and bar charts.
- A column such as `1.250` next to decimal commas is read as thousands, not as 1.25.
- European amounts such as `12,50 €` and `12,5%` are read, so their column is no longer left out.
- Empty rows of bare separators at the end of a file are ignored.
- A comma inside a quoted column name no longer confuses the separator detection.
- Amounts in brackets, such as `(1,200)`, are read as negative.
- Amounts with a space after the currency sign, such as `$ 1,200`, are read.
- A column with `NA`, `N/A` or `-` for missing values is still plotted.
- `--target` flag on the command line.
- `Chart::target` draws a dashed goal or limit line.
- Numbers with a decimal comma, such as `12,50` or `1.234,50`, are read.

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## 0.2.1

- Control characters in the data no longer produce an invalid SVG
- Huge values (above 1e300) are treated as missing instead of crashing

## [Unreleased]

## [0.2.0] - 2026-12-22

### Added
- `BarList`: horizontal bar charts for rankings and long category names, with sorting, a top-N limit, value labels at the bar ends, negative values, and long labels shortened with "…" (the full text stays in the tooltip). CLI: `atlas-chart hbar`.
- `Sparkline`: tiny trend charts with no axes, transparent by default so they fit light and dark pages. CLI: `atlas-chart spark`.

## [0.1.0] - 2026-12-18

### Added
- Line, area, grouped bar, scatter and candlestick charts rendered to standalone SVG.
- Round-number axis ticks, compact labels, and a validated colorblind-safe palette in dark and light themes.
- Direct line-end labels, automatic legends, hover tooltips, and a generated text description for screen readers.
- CSV reader with separator detection, quoted fields, and currency, percentage and thousands formats.
- `atlas-chart` CLI with clear errors and exit codes.
- CI on Linux, macOS and Windows with an up-to-date check for the README gallery, plus release builds.

[Unreleased]: https://github.com/Arax7X/atlas-chart/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/Arax7X/atlas-chart/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Arax7X/atlas-chart/releases/tag/v0.1.0
