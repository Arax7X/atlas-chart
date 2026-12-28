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
