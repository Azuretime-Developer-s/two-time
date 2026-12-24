use std::process::Command;

#[test]
fn dash_c_runs_the_command_with_sh() {
    let out = Command::new(env!("CARGO_BIN_EXE_two-time"))
        .args(["-c", "echo rp | tr a-z A-Z; exit 3"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "RP\n");
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn login_flags_before_dash_c() {
    for flags in [&["-lc"][..], &["-l", "-c"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_two-time")).args(flags).arg("echo ok").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "ok\n", "{flags:?}");
    }
}

#[test]
fn version() {
    let out = Command::new(env!("CARGO_BIN_EXE_two-time")).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "two-time 1.2.2\n");
}
