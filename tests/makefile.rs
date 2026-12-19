use std::process::Command;

fn dry_run(args: &[&str]) -> Vec<String> {
    let output = Command::new("make")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL")
        .env_remove("ARGS")
        .arg("-n")
        .args(args)
        .output()
        .unwrap();

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.trim().to_string())
        .collect()
}

#[test]
fn host_make_test_passes_args_to_dev_mk() {
    let lines = dry_run(&["test", "ARGS=--test server_port"]);

    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("make -f dev.mk test ARGS=\"--test server_port\"")),
        "host `make test ARGS=...` should pass ARGS to dev.mk, got:\n{lines:#?}"
    );
}

#[test]
fn host_make_test_without_args_runs_plain_dev_mk_test() {
    let lines = dry_run(&["test"]);

    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("make -f dev.mk test")),
        "host `make test` should run dev.mk test without extra arguments, got:\n{lines:#?}"
    );
}

#[test]
fn dev_mk_test_passes_args_to_cargo_test() {
    let lines = dry_run(&["-f", "dev.mk", "test", "ARGS=--test server_port"]);

    assert!(
        lines
            .iter()
            .any(|line| line == "cargo test --test server_port"),
        "dev.mk `test ARGS=...` should pass ARGS to cargo test, got:\n{lines:#?}"
    );
}

#[test]
fn dev_mk_test_without_args_runs_plain_cargo_test() {
    let lines = dry_run(&["-f", "dev.mk", "test"]);

    assert!(
        lines.iter().any(|line| line == "cargo test"),
        "dev.mk `test` should run cargo test without extra arguments, got:\n{lines:#?}"
    );
}
