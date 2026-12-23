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
