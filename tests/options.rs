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
