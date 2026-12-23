use std::process::Command;

fn invoke(args: &[&str], status: i32) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_interleave"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(status), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn checks_are_suitable_for_ci() {
    assert!(invoke(&["check", "rolling"], 1).contains("FAIL  expected 1 order, got 2"));
    assert!(invoke(&["check", "rollback", "--bridge"], 0).contains("PASS"));
    assert!(invoke(&["sweep"], 1).contains("24/112"));
    assert!(invoke(&["sweep", "--bridge"], 0).contains("0/112"));
}

#[test]
fn demo_is_informational_and_invalid_input_is_distinct() {
    assert!(invoke(&["demo"], 0).contains("FAIL"));
    invoke(&["check", "unknown"], 2);
    invoke(&["demo", "--bridge"], 2);
    invoke(&[], 2);
}
