use std::process::Command;

#[test]
fn cli_bootstrap_demo_verify_and_neg_controls_succeed() {
    let bin = env!("CARGO_BIN_EXE_trophic");
    let root = std::env::temp_dir().join("tl_cli_e2e_test");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();

    let ledger_dir = root.join("ledger");
    let demo_dir = root.join("demo");
    let export_path = root.join("web.graphml");

    let out = Command::new(bin)
        .args(["bootstrap", "--out-dir", ledger_dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "bootstrap stderr: {}", String::from_utf8_lossy(&out.stderr));

    let out = Command::new(bin)
        .args(["resolve", "--ledger", ledger_dir.to_str().unwrap(), "--name", "Felis concolor", "--year", "1985"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Puma concolor"));

    let out = Command::new(bin)
        .args(["demo", "--run-id", "ci-test", "--out-dir", demo_dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "demo stderr: {}", String::from_utf8_lossy(&out.stderr));

    let out = Command::new(bin)
        .args(["verify", "--bundle", demo_dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "verify stderr: {}", String::from_utf8_lossy(&out.stderr));

    let out = Command::new(bin)
        .args(["neg-controls", "--bundle", demo_dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "neg-controls stderr: {}", String::from_utf8_lossy(&out.stderr));

    let out = Command::new(bin)
        .args(["export", "--ledger", ledger_dir.to_str().unwrap(), "--biome", "forest", "--format", "graphml", "--out", export_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(std::fs::read_to_string(&export_path).unwrap().contains("<graphml"));

    let _ = std::fs::remove_dir_all(&root);
}
