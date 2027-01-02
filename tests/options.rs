use std::process::Command;

#[test]
fn options_a_chart_would_ignore_are_refused() {
    let file = std::env::temp_dir().join(format!("options-{}.csv", std::process::id()));
    std::fs::write(&file, "day,sales\n1,10\n2,20\n").unwrap();
    let run = |kind: &str, extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
            .args([kind, file.to_str().unwrap()])
            .args(extra)
            .output()
            .unwrap()
            .status
            .code()
    };
    for kind in ["hbar", "spark"] {
        assert_eq!(run(kind, &["--cumulative"]), Some(2), "{kind}");
        assert_eq!(run(kind, &["--average", "2"]), Some(2), "{kind}");
        assert_eq!(run(kind, &["--target", "15"]), Some(2), "{kind}");
    }
    assert_eq!(run("spark", &["--sum"]), Some(2));
    assert_eq!(run("bar", &["--sort", "desc"]), Some(2));
    assert_eq!(run("line", &["--top", "1"]), Some(2));
    assert_eq!(run("hbar", &["--sum", "--sort", "desc", "--top", "1"]), Some(0));
}

#[test]
fn accounting_amounts_are_read() {
    let n = atlas_chart::csv::parse_number;
    assert_eq!(n("$(1,200.00)"), Some(-1200.0));
    assert_eq!(n("  $ (45)"), Some(-45.0));
    assert_eq!(n("  $-   "), Some(0.0));
}

#[test]
fn amounts_with_a_currency_code_are_read() {
    let n = atlas_chart::csv::parse_number;
    assert_eq!(n("USD 1,200"), Some(1200.0));
    assert_eq!(n("40 CHF"), Some(40.0));
    assert_eq!(n("EUR"), None);
    let t = atlas_chart::csv::Table::parse("m;v\nJan;EUR 12,50\nFeb;1.250,00 EUR\n").unwrap();
    assert_eq!(t.numbers(1).unwrap(), vec![12.5, 1250.0]);
}

#[test]
fn swiss_grouping_and_typographic_minus_are_read() {
    let n = atlas_chart::csv::parse_number;
    assert_eq!(n("1'234'567.50"), Some(1234567.5));
    assert_eq!(n("CHF 1\u{2019}200"), Some(1200.0));
    assert_eq!(n("\u{2212}5"), Some(-5.0));
    assert_eq!(n("5'11"), None);
}
