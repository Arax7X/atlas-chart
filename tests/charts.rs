use atlas_chart::csv::{parse_number, Table};
use atlas_chart::scale::{format_number, Ticks};
use atlas_chart::{Candle, Chart, ChartError, Theme};
use std::process::Command;

fn parse(svg: &str) -> roxmltree::Document<'_> {
    roxmltree::Document::parse(svg).unwrap_or_else(|e| panic!("invalid SVG: {e}\n{svg}"))
}

fn count(doc: &roxmltree::Document, tag: &str) -> usize {
    doc.descendants().filter(|n| n.has_tag_name(tag)).count()
}

fn month_chart() -> Chart {
    Chart::new().title("Revenue").labels(["Jan", "Feb", "Mar", "Apr"])
}

#[test]
fn ticks_are_nice() {
    assert_eq!(
        Ticks::new(3.2, 97.0, 5).values,
        [0.0, 20.0, 40.0, 60.0, 80.0, 100.0]
    );
    assert_eq!(Ticks::new(0.13, 0.87, 5).values, [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    assert_eq!(
        Ticks::new(-35.0, 42.0, 5).values,
        [-40.0, -20.0, 0.0, 20.0, 40.0, 60.0]
    );
    let flat = Ticks::new(5.0, 5.0, 5);
    assert!(flat.min < 5.0 && flat.max > 5.0);
}

#[test]
fn numbers_are_compact() {
    assert_eq!(format_number(0.0, 1000.0), "0");
    assert_eq!(format_number(1500.0, 500.0), "1500");
    assert_eq!(format_number(12_500.0, 2_500.0), "12.5k");
    assert_eq!(format_number(20000.0, 5000.0), "20k");
    assert_eq!(format_number(2_500_000.0, 500_000.0), "2.5M");
    assert_eq!(format_number(0.25, 0.05), "0.25");
    assert_eq!(format_number(-0.0001, 0.1), "0.0"); // never "-0.0"
}

#[test]
fn every_kind_renders_valid_svg() {
    let charts = vec![
        month_chart().line("a", [1.0, 2.0, 3.0, 2.5]),
        month_chart().area("a", [1.0, 2.0, 3.0, 2.5]),
        month_chart()
            .bar("a", [1.0, 2.0, 3.0, 2.5])
            .bar("b", [2.0, 1.0, 4.0, 3.0]),
        Chart::new().scatter("p", [(1.0, 2.0), (3.0, 4.0), (5.0, 1.0)]),
        month_chart().candles([
            Candle {
                open: 10.0,
                high: 12.0,
                low: 9.0,
                close: 11.0,
            },
            Candle {
                open: 11.0,
                high: 11.5,
                low: 8.0,
                close: 8.5,
            },
            Candle {
                open: 8.5,
                high: 10.0,
                low: 8.0,
                close: 9.5,
            },
            Candle {
                open: 9.5,
                high: 13.0,
                low: 9.0,
                close: 12.5,
            },
        ]),
    ];
    for (i, chart) in charts.into_iter().enumerate() {
        for theme in [Theme::dark(), Theme::light()] {
            let svg = chart.clone().theme(theme).to_svg().unwrap();
            let doc = parse(&svg);
            assert_eq!(doc.root_element().tag_name().name(), "svg", "chart {i}");
            assert_eq!(doc.root_element().attribute("role"), Some("img"));
            assert!(
                count(&doc, "title") >= 1 && count(&doc, "desc") == 1,
                "chart {i} lacks accessible text"
            );
        }
    }
}

#[test]
fn grouped_bars_have_one_path_per_value_and_tooltips() {
    let svg = month_chart()
        .bar("2025", [1.0, 2.0, 3.0, 4.0])
        .bar("2026", [2.0, 3.0, 4.0, 5.0])
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let bars: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("path") && n.children().any(|c| c.has_tag_name("title")))
        .collect();
    assert_eq!(bars.len(), 8);
    assert!(svg.contains("<title>Mar: 2026 4</title>"));
}

#[test]
fn negative_bars_grow_down_from_zero() {
    let svg = month_chart()
        .bar("profit", [5.0, -3.0, 2.0, -1.0])
        .to_svg()
        .unwrap();
    assert!(
        svg.contains(">-2<") || svg.contains(">-4<"),
        "axis should go below zero"
    );
    parse(&svg);
}

#[test]
fn missing_values_break_the_line() {
    let svg = month_chart()
        .line("a", [1.0, f64::NAN, 3.0, 4.0])
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let lines = doc
        .descendants()
        .filter(|n| n.has_tag_name("path") && n.attribute("fill") == Some("none"))
        .count();
    assert_eq!(lines, 2);
}

#[test]
fn legend_rules() {
    // One series: no legend.
    let one = month_chart().bar("only", [1.0, 2.0, 3.0, 4.0]).to_svg().unwrap();
    assert!(!one.contains(">only</text>"));
    // Two bar series: a legend.
    let two = month_chart()
        .bar("a", [1.0; 4])
        .bar("b", [2.0; 4])
        .to_svg()
        .unwrap();
    assert!(two.contains(">a</text>") && two.contains(">b</text>"));
    // Two to four lines: named at their ends, so each name appears exactly once.
    let lines = month_chart()
        .line("web", [1.0, 2.0, 3.0, 4.0])
        .line("ios", [2.0, 2.5, 3.0, 3.5])
        .to_svg()
        .unwrap();
    assert_eq!(lines.matches(">web</text>").count(), 1);
    // Candles explain up and down.
    let candles = month_chart()
        .candles(
            [Candle {
                open: 1.0,
                high: 2.0,
                low: 0.5,
                close: 1.5,
            }; 4],
        )
        .to_svg()
        .unwrap();
    assert!(candles.contains("Close above open"));
}

#[test]
fn text_is_escaped() {
    let svg = Chart::new()
        .title("R&D <costs> \"2026\"")
        .labels(["A&B"])
        .bar("x<y", [1.0])
        .to_svg()
        .unwrap();
    parse(&svg);
    assert!(svg.contains("R&amp;D &lt;costs&gt; &quot;2026&quot;"));
}

#[test]
fn errors() {
    assert_eq!(Chart::new().to_svg().unwrap_err(), ChartError::NoData);
    assert_eq!(
        month_chart()
            .line("a", [1.0; 4])
            .scatter("p", [(1.0, 1.0)])
            .to_svg()
            .unwrap_err(),
        ChartError::MixedAxes
    );
    assert!(matches!(
        month_chart().line("a", [1.0, 2.0]).to_svg(),
        Err(ChartError::LengthMismatch { got: 2, .. })
    ));
    let mut many = Chart::new();
    for i in 0..4 {
        many = many.scatter(format!("s{i}"), [(1.0, 1.0)]);
    }
    assert!(matches!(
        many.to_svg(),
        Err(ChartError::TooManySeries { max: 3, .. })
    ));
    let mut bars = month_chart();
    for i in 0..9 {
        bars = bars.bar(format!("s{i}"), [1.0; 4]);
    }
    assert!(matches!(
        bars.to_svg(),
        Err(ChartError::TooManySeries { max: 8, .. })
    ));
}

#[test]
fn csv_parsing() {
    let t = Table::parse("date,\"Sales, EU\",note\n2026-01,\"1,200\",\"says \"\"hi\"\"\"\n2026-02,,ok\n")
        .unwrap();
    assert_eq!(t.headers, ["date", "Sales, EU", "note"]);
    assert_eq!(t.rows[0][2], "says \"hi\"");
    let sales = t.numbers(t.column("sales, eu").unwrap()).unwrap();
    assert_eq!(sales[0], 1200.0);
    assert!(sales[1].is_nan());
    assert_eq!(t.numeric_columns(), [1]);
    assert_eq!(t.column("2").unwrap(), 1);
    assert!(t.column("nope").is_err());

    let semi = Table::parse("a;b\n1;2\n").unwrap();
    assert_eq!(semi.headers, ["a", "b"]);
    assert!(Table::parse("a,b\n1,2,3\n").is_err());
}

#[test]
fn number_parsing() {
    assert_eq!(parse_number("$1,234.50"), Some(1234.5));
    assert_eq!(parse_number("-12%"), Some(-12.0));
    assert_eq!(parse_number("1_000"), Some(1000.0));
    assert_eq!(parse_number("1,5"), None); // ambiguous, refused instead of guessed
    assert_eq!(parse_number("abc"), None);
}

fn cli(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into(),
        String::from_utf8_lossy(&out.stderr).into(),
    )
}

#[test]
fn cli_renders_every_example() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let data = |f: &str| format!("{dir}/examples/data/{f}");
    for (kind, file, extra) in [
        ("bar", "revenue.csv", vec![]),
        ("line", "users.csv", vec![]),
        ("area", "storage.csv", vec!["--theme", "light"]),
        ("scatter", "latency.csv", vec!["-x", "payload_kb"]),
        ("candle", "prices.csv", vec!["-x", "date"]),
    ] {
        let path = data(file);
        let mut args = vec![kind, path.as_str()];
        args.extend(extra);
        let (ok, svg, err) = cli(&args);
        assert!(ok, "{kind}: {err}");
        parse(&svg);
    }
}

#[test]
fn cli_reports_bad_input() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let (ok, _, err) = cli(&["pie", &format!("{dir}/examples/data/revenue.csv")]);
    assert!(!ok && err.contains("unknown chart kind"));
    let (ok, _, err) = cli(&["line", &format!("{dir}/examples/data/revenue.csv"), "-y", "nope"]);
    assert!(!ok && err.contains("no column named"));
    let (ok, _, err) = cli(&["line", "/does/not/exist.csv"]);
    assert!(!ok && err.contains("can't read"));
}

use atlas_chart::{BarList, Order, Sparkline};

#[test]
fn bar_list_sorts_trims_and_labels() {
    let svg = BarList::new()
        .title("Top <pages>")
        .items([("b", 20.0), ("a", 50.0), ("c", 5.0), ("d", f64::NAN)])
        .order(Order::Descending)
        .top(2)
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let bars: Vec<String> = doc
        .descendants()
        .filter(|n| n.has_tag_name("path"))
        .filter_map(|n| {
            n.children()
                .find(|c| c.has_tag_name("title"))
                .and_then(|t| t.text())
                .map(String::from)
        })
        .collect();
    assert_eq!(bars, ["a: 50", "b: 20"]);
    assert!(svg.contains("Top &lt;pages&gt;"));
}

#[test]
fn bar_list_handles_negatives_and_long_labels() {
    let long = "a very long category name that would never fit in the label column at all";
    let svg = BarList::new()
        .width(400)
        .item(long, -12.0)
        .item("gain", 30.0)
        .to_svg()
        .unwrap();
    parse(&svg);
    assert!(svg.contains("…"), "long label should be shortened");
    assert!(
        svg.contains(&format!("<title>{long}: -12</title>")),
        "full label stays in the tooltip"
    );
    assert_eq!(BarList::new().to_svg().unwrap_err(), ChartError::NoData);
}

#[test]
fn sparkline_basics() {
    let svg = Sparkline::new([1.0, 3.0, f64::NAN, 2.0, 5.0])
        .label("Signups")
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let lines = doc
        .descendants()
        .filter(|n| n.has_tag_name("path") && n.attribute("fill") == Some("none"))
        .count();
    assert_eq!(lines, 2, "a gap splits the line");
    assert!(svg.contains("Signups: 4 values, from 1 to 5, lowest 1, highest 5."));
    assert!(!svg.contains("<rect"), "transparent by default");
    let flat = Sparkline::new([7.0, 7.0, 7.0]).background(true).to_svg().unwrap();
    parse(&flat);
    assert!(flat.contains("<rect"));
    assert_eq!(
        Sparkline::new([f64::NAN]).to_svg().unwrap_err(),
        ChartError::NoData
    );
}

#[test]
fn cli_hbar_and_spark() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let pages = format!("{dir}/examples/data/pages.csv");
    let (ok, svg, err) = cli(&[
        "hbar", &pages, "-x", "page", "-y", "visits", "--sort", "desc", "--top", "3",
    ]);
    assert!(ok, "{err}");
    let doc = parse(&svg);
    assert_eq!(doc.descendants().filter(|n| n.has_tag_name("path")).count(), 3);
    let (ok, _, err) = cli(&["hbar", &pages, "--sort", "sideways"]);
    assert!(!ok && err.contains("--sort expects"));
    let (ok, svg, err) = cli(&["spark", &format!("{dir}/examples/data/prices.csv"), "-y", "close"]);
    assert!(ok, "{err}");
    parse(&svg);
    let (ok, _, err) = cli(&[
        "spark",
        &format!("{dir}/examples/data/users.csv"),
        "-y",
        "Web,iOS",
    ]);
    assert!(!ok && err.contains("takes one -y column"));
}

#[test]
fn control_characters_do_not_break_the_svg() {
    let svg = Chart::new()
        .title("a\u{1}b")
        .labels(["x\u{0}", "y"])
        .bar("s\u{1f}", [1.0, 2.0])
        .to_svg()
        .unwrap();
    parse(&svg);
}

#[test]
fn absurd_values_do_not_panic() {
    assert!(parse_number("1e308").is_none());
    let t = Ticks::new(-1e308, 1e308, 5);
    assert!(!t.values.is_empty() && t.values.len() < 100);
}

#[test]
fn decimal_commas_are_read() {
    let t = Table::parse("m;value\nJan;12,50\nFeb;1.234,5\nMar;7\n").unwrap();
    assert_eq!(t.numbers(1).unwrap(), [12.5, 1234.5, 7.0]);
    assert_eq!(t.numeric_columns(), [1]);
    let us = Table::parse("m;value\nJan;1,234\nFeb;2.5\n").unwrap();
    assert_eq!(us.numbers(1).unwrap(), [1234.0, 2.5]);
}

#[test]
fn a_target_line_is_drawn_inside_the_axis() {
    let svg = month_chart()
        .bar("sales", [1.0, 2.0, 3.0, 4.0])
        .target(10.0)
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let line = doc
        .descendants()
        .find(|n| n.attribute("class") == Some("target"))
        .unwrap();
    assert!(line.attribute("y1").unwrap().parse::<f64>().unwrap() > 0.0);
}

#[test]
fn target_flag_needs_a_number() {
    let out = Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
        .args(["line", "-", "--target", "soon"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn hbar_sum_merges_labels() {
    let file = std::env::temp_dir().join(format!("sum-{}.csv", std::process::id()));
    std::fs::write(&file, "page,visits\nhome,2\ndocs,1\nhome,3\n").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
        .args(["hbar", file.to_str().unwrap(), "--sum"])
        .output()
        .unwrap();
    let svg = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    assert_eq!(svg.matches(">home<").count(), 1, "{svg}");
}

#[test]
fn placeholders_for_missing_values_keep_the_column_numeric() {
    let t = atlas_chart::csv::Table::parse("m,a\nJan,5\nFeb,NA\nMar,n/a\nApr,-\nMay,null\n").unwrap();
    assert_eq!(t.numeric_columns(), vec![1]);
    let values = t.numbers(1).unwrap();
    assert_eq!(values[0], 5.0);
    assert!(values[1..].iter().all(|v| v.is_nan()));
}

#[test]
fn a_space_after_the_currency_sign_is_fine() {
    use atlas_chart::csv::parse_number;
    assert_eq!(parse_number("$ 1,200"), Some(1200.0));
    assert_eq!(parse_number("€ 2,300.50"), Some(2300.5));
}

#[test]
fn amounts_in_brackets_are_negative() {
    use atlas_chart::csv::parse_number;
    assert_eq!(parse_number("(1,200)"), Some(-1200.0));
    assert_eq!(parse_number("($45.50)"), Some(-45.5));
    assert_eq!(parse_number("(-5)"), None);
    assert_eq!(parse_number("()"), None);
}

#[test]
fn small_values_are_not_shown_as_zero() {
    let svg = atlas_chart::BarList::new()
        .item("error rate", 0.004)
        .item("eur usd", 1.0842)
        .item("drift", -0.001)
        .item("visits", 12.5)
        .to_svg()
        .unwrap();
    for text in [">0.004<", ">1.0842<", ">-0.001<", ">12.5<"] {
        assert!(svg.contains(text), "{text}");
    }
}

#[test]
fn large_values_are_written_without_padding_zeros() {
    let svg = atlas_chart::BarList::new()
        .item("a", 42_000.0)
        .item("b", 45_532.0)
        .item("c", 1_234_567.0)
        .item("d", 999_999.0)
        .to_svg()
        .unwrap();
    for text in [">42k<", ">45.53k<", ">1.23M<", ">1M<"] {
        assert!(svg.contains(text), "{text}");
    }
}

#[test]
fn a_long_legend_wraps_instead_of_leaving_the_chart() {
    let mut chart = atlas_chart::Chart::new().labels(["Q1"]);
    for i in 0..6 {
        chart = chart.bar(format!("Revenue in region number {i}"), [1.0]);
    }
    let svg = chart.to_svg().unwrap();
    let starts: Vec<(f64, f64)> = svg
        .split("<text x=\"")
        .skip(1)
        .filter(|t| t.split("</text>").next().unwrap().contains("Revenue in region"))
        .map(|t| {
            let mut parts = t.split('"');
            let x = parts.next().unwrap().parse().unwrap();
            let y = parts.nth(1).unwrap().parse().unwrap();
            (x, y)
        })
        .collect();
    assert_eq!(starts.len(), 6);
    assert!(starts.iter().all(|s| s.0 < 960.0 - 150.0), "{starts:?}");
    assert!(starts[5].1 > starts[0].1, "{starts:?}");
}

#[test]
fn newest_first_dates_are_drawn_oldest_to_newest() {
    let path = std::env::temp_dir().join(format!("newest-{}.csv", std::process::id()));
    let csv = path.to_str().unwrap();
    std::fs::write(
        &path,
        "date,close\n2026-01-03,103\n2026-01-02,102\n2026-01-01,101\n",
    )
    .unwrap();
    let (ok, svg, err) = cli(&["spark", csv, "-y", "close"]);
    assert!(ok, "{err}");
    assert!(svg.contains("from 101 to 103"), "{svg}");
    assert!(err.contains("newest first"), "{err}");
    // A ranking keeps the order of the file.
    let (ok, svg, _) = cli(&["hbar", csv]);
    assert!(ok && svg.find("2026-01-03") < svg.find("2026-01-01"));
}

#[test]
fn commas_inside_a_quoted_header_are_not_separators() {
    let t = Table::parse("month;\"Sales, net, EUR\"\nJan;10\n").unwrap();
    assert_eq!(t.headers, ["month", "Sales, net, EUR"]);
    let t = Table::parse("month\t\"Sales, net, EUR\"\nJan\t10\n").unwrap();
    assert_eq!(t.rows[0], ["Jan", "10"]);
}

#[test]
fn trailing_rows_of_bare_separators_are_not_data() {
    let t = Table::parse("month,sales\nJan,10\n,\nMar,12\n,\n , \n,").unwrap();
    assert_eq!(t.rows.len(), 3, "a gap in the middle stays");
    assert_eq!(t.text(0), ["Jan", "", "Mar"]);
}

#[test]
fn amounts_may_end_in_a_currency_sign_or_percent() {
    let t =
        Table::parse("m;cost;share;loss\nJan;10,50 €;12,5%;(1,50 €)\nFeb;1.200,00€;8,0 %;2,00 €\n").unwrap();
    assert_eq!(t.numeric_columns(), [1, 2, 3]);
    assert_eq!(t.numbers(1).unwrap(), [10.5, 1200.0]);
    assert_eq!(t.numbers(2).unwrap(), [12.5, 8.0]);
    assert_eq!(t.numbers(3).unwrap(), [-1.5, 2.0]);
    assert_eq!(parse_number("99 $"), Some(99.0));
    assert_eq!(parse_number("€"), None);
}

#[test]
fn bar_and_line_charts_can_sum_repeated_labels() {
    let file = std::env::temp_dir().join(format!("sum-bar-{}.csv", std::process::id()));
    std::fs::write(&file, "month,sales\nJan,10\nJan,32\nFeb,5\n").unwrap();
    for kind in ["bar", "line", "area"] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
            .args([kind, file.to_str().unwrap(), "--sum", "--target", "avg"])
            .output()
            .unwrap();
        let svg = String::from_utf8(out.stdout).unwrap();
        assert!(out.status.success(), "{kind}");
        assert!(svg.contains("42"), "{kind}: Jan is 10 + 32");
        assert_eq!(svg.matches(">Jan<").count(), 1, "{kind}");
    }
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
        .args(["candle", file.to_str().unwrap(), "--sum"])
        .output()
        .unwrap();
    std::fs::remove_file(&file).unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn decimal_commas_with_three_or_four_places_are_not_thousands() {
    let t = Table::parse("d;v;w\na;0,125;1,2345\nb;-0,250;2,5\n").unwrap();
    assert_eq!(t.numbers(1).unwrap(), [0.125, -0.25]);
    assert_eq!(t.numbers(2).unwrap(), [1.2345, 2.5]);
    assert_eq!(t.numeric_columns(), [1, 2]);
}

#[test]
fn axis_labels_stay_distinct_when_the_steps_are_tiny_next_to_the_values() {
    use atlas_chart::scale::Ticks;
    for (lo, hi) in [
        (1_000_000.0, 1_000_001.0),
        (0.000_000_1, 0.000_000_9),
        (20_000.0, 20_000.5),
    ] {
        let t = Ticks::new(lo, hi, 6);
        let mut labels: Vec<String> = t.values.iter().map(|v| t.label(*v)).collect();
        labels.dedup();
        assert_eq!(labels.len(), t.values.len(), "{lo}..{hi}: {labels:?}");
    }
}

#[test]
fn thousands_may_be_grouped_with_spaces() {
    use atlas_chart::csv::parse_number;
    assert_eq!(parse_number("12 345"), Some(12_345.0));
    assert_eq!(parse_number("-1\u{202f}234\u{202f}567.5 €"), Some(-1_234_567.5));
    let t = Table::parse("d;v\na;1\u{a0}234,50\n").unwrap();
    assert_eq!(t.numbers(1).unwrap(), [1234.5]);
    for text in ["1 2", "070 123 456", "12 3456"] {
        assert_eq!(parse_number(text), None, "{text}");
    }
}

#[test]
fn names_of_lines_that_end_together_stay_on_the_chart() {
    let mut chart = Chart::new().labels(["Mon", "Tue"]);
    for name in ["timeouts", "refused", "resets", "other"] {
        chart = chart.line(name, [5.0, 0.0]);
    }
    let svg = chart.to_svg().unwrap();
    let doc = parse(&svg);
    let mut ys: Vec<f64> = ["timeouts", "refused", "resets", "other"]
        .iter()
        .map(|name| {
            let text = doc
                .descendants()
                .find(|n| n.has_tag_name("text") && n.text() == Some(name))
                .unwrap();
            text.attribute("y").unwrap().parse().unwrap()
        })
        .collect();
    ys.sort_by(f64::total_cmp);
    assert!(ys[3] <= 540.0 - 36.0, "{ys:?}");
    assert!(ys.windows(2).all(|w| w[1] - w[0] >= 14.9), "{ys:?}");
}

#[test]
fn wide_characters_get_room_for_their_names() {
    let name = "東京本社の売上高合計";
    let svg = Chart::new()
        .size(640, 360)
        .labels(["a", "b"])
        .line(name, [1.0, 2.0])
        .line("大阪支社の売上高合計", [3.0, 4.0])
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let text = doc.descendants().find(|n| n.text() == Some(name)).unwrap();
    let x: f64 = text.attribute("x").unwrap().parse().unwrap();
    // Ten full-width characters at 12px.
    assert!(x + 120.0 <= 640.0, "starts at {x}");
}

#[test]
fn a_negative_value_does_not_cover_the_name_of_its_bar() {
    let svg = atlas_chart::BarList::new()
        .item("North region", -200.0)
        .item("South region", 150.0)
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let x = |t: &str| -> f64 {
        let node = doc
            .descendants()
            .find(|n| {
                n.has_tag_name("text") && n.text() == Some(t) && n.attribute("text-anchor") == Some("end")
            })
            .unwrap();
        node.attribute("x").unwrap().parse().unwrap()
    };
    // Both are right-aligned, and "-200" is about 27px wide at 12px.
    assert!(x("-200") - 27.0 >= x("North region"));
}

#[test]
fn a_column_with_spreadsheet_or_nan_gaps_is_still_plotted() {
    let t = Table::parse("day,lookup,score\na,1,NaN\nb,#N/A,2\n").unwrap();
    assert_eq!(t.numeric_columns(), [1, 2]);
    assert!(t.numbers(1).unwrap()[1].is_nan());
    assert!(t.numbers(2).unwrap()[0].is_nan());
}

#[test]
fn long_x_labels_are_shortened_and_stay_on_the_chart() {
    let names: Vec<String> = (0..4)
        .map(|i| format!("https://example.com/a/really/long/path/that/goes/on/and/on/page-{i}"))
        .collect();
    let svg = Chart::new()
        .size(640, 360)
        .labels(names)
        .line("hits", [1.0, 2.0, 3.0, 4.0])
        .to_svg()
        .unwrap();
    let doc = parse(&svg);
    let shown: Vec<(&str, f64)> = doc
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .filter_map(|n| Some((n.text()?, n.attribute("x")?.parse().ok()?)))
        .filter(|(t, _)| t.starts_with("https"))
        .collect();
    assert!(shown.len() >= 2, "{shown:?}");
    for (text, x) in &shown {
        assert!(text.contains('…') && text.contains("page-"), "{text}");
        // About 6px a character, centred on x.
        let half = text.chars().count() as f64 * 3.0;
        assert!(*x - half >= 0.0 && *x + half <= 640.0, "{text} at {x}");
    }
}
