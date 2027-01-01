use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    let executable = env!("CARGO_BIN_EXE_socion-host");
    Command::new(executable)
        .args(args)
        .output()
        .expect("run socion-host")
}

#[test]
fn runs_the_scripted_follow_demo() {
    let output = run(&[]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8(output.stdout).expect("UTF-8 demo output");
    assert!(
        stdout.starts_with(
            "00:00 Deterministic demo with 50 people and 2 scripted actors (Emma and Alex).\n"
        ),
        "{stdout}"
    );
    assert!(
        stdout.lines().any(|line| line.starts_with("14:28 ")),
        "{stdout}"
    );
    assert!(
        stdout.ends_with("17:53 Emma follows Alex at the end of the demo.\n"),
        "{stdout}"
    );
}

#[test]
fn withdrawing_the_request_changes_the_outcome() {
    let output = run(&["--withdraw"]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8(output.stdout).expect("UTF-8 demo output");
    assert!(
        stdout.lines().any(|line| line.starts_with("17:51 ")),
        "{stdout}"
    );
    assert!(
        stdout.ends_with("17:53 Emma does not follow Alex at the end of the demo.\n"),
        "{stdout}"
    );
}

#[test]
fn help_describes_the_withdrawal_option() {
    let output = run(&["--help"]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8(output.stdout).expect("UTF-8 help output");
    assert!(stdout.starts_with("Usage: "), "{stdout}");
    assert!(stdout.contains("--withdraw"), "{stdout}");
}

#[test]
fn invalid_arguments_fail_with_usage() {
    for args in [&["--unknown"][..], &["--withdraw", "--help"][..]] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");

        let stderr = String::from_utf8(output.stderr).expect("UTF-8 error output");
        assert!(stderr.contains("Usage: "), "{stderr}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn reports_stdout_write_failure_without_panicking() {
    use std::fs::OpenOptions;

    for args in [&[][..], &["--withdraw"][..], &["--help"][..]] {
        let stdout = OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("open /dev/full");
        let output = Command::new(env!("CARGO_BIN_EXE_socion-host"))
            .args(args)
            .stdout(stdout)
            .output()
            .expect("run socion-host with a failing stdout");

        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.starts_with("Could not "), "{args:?}: {stderr}");
    }
}
