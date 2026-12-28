use std::process::Command;

#[test]
fn average_target_matches_the_same_number_typed_in() {
    let file = std::env::temp_dir().join(format!("target-{}.csv", std::process::id()));
    std::fs::write(&file, "day,sales\n1,10\n2,20\n3,30\n").unwrap();
    let chart = |target: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
            .args(["line", file.to_str().unwrap(), "-y", "sales", "--target", target])
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(chart("avg"), chart("20"));
    assert_ne!(chart("avg"), chart("25"));
}

#[test]
fn average_target_is_refused_for_candles() {
    let file = std::env::temp_dir().join(format!("candle-{}.csv", std::process::id()));
    std::fs::write(&file, "day,open,high,low,close,volume\n1,1,2,1,2,9000\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_atlas-chart"))
        .args(["candle", file.to_str().unwrap(), "--target", "avg"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("candle"));
}
