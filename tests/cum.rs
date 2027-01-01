use std::process::{Command, Output};

fn render(kind: &str, csv: &str, extra: &[&str]) -> Output {
    let file = std::env::temp_dir().join(format!("atlas-cum-{}-{kind}.csv", std::process::id()));
    std::fs::write(&file, csv).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
        .arg(kind)
        .arg(&file)
        .args(extra)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&file);
    out
}

#[test]
fn it_changes_the_values_only_where_it_makes_sense() {
    let svg = render("line", "day,sales\nmon,10\ntue,20\n", &["--cumulative"]);
    assert!(svg.status.success());
    assert!(String::from_utf8_lossy(&svg.stdout).contains("30"));
    assert!(!render("candle", "day,sales\nmon,10\n", &["--cumulative"])
        .status
        .success());
}
