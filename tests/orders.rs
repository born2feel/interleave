use interleave_lab::orders::{CASES, Policy, Scenario, Version, Worker, matrix, run};

#[test]
fn isolated_releases_pass_while_both_transitions_break() {
    assert_eq!(
        CASES.map(|(_, case)| run(case, Policy::Rename).orders),
        [1, 1, 2, 2]
    );
}

#[test]
fn exact_same_input_repeats_the_trace() {
    let case = Scenario::new(Version::V1, Version::V2);
    let first = run(case, Policy::Rename);
    assert_eq!(first, run(case, Policy::Rename));
    assert_eq!(
        first.trace[0],
        "t=1  A/V1  created order #1, wrote req:42, reply lost"
    );
    assert_eq!(first.trace[1], "t=3  worker B switched to V2");
    assert_eq!(
        first.trace[3],
        "t=5  B/V2  created order #2, wrote order:42"
    );
}

#[test]
fn bridge_handles_all_routes_and_reply_outcomes() {
    assert_eq!(matrix().count(), 112);
    for case in matrix() {
        assert_eq!(run(case, Policy::Bridge).orders, 1, "{case:?}");
    }
}

#[test]
fn rename_fails_exactly_when_a_retry_crosses_key_formats() {
    let mut failed = 0;
    for case in matrix() {
        let first_switched = case.first == Worker::B && case.switch_at <= 1;
        let retry_switched = case.retry == Worker::B && case.switch_at <= 5;
        let duplicate = case.drop_ack && first_switched != retry_switched;
        let out = run(case, Policy::Rename);
        assert_eq!(out.orders, 1 + usize::from(duplicate), "{case:?}");
        failed += usize::from(!out.passed());
    }
    assert_eq!(failed, 24);
}

#[test]
fn acknowledged_request_is_never_retried() {
    let mut case = Scenario::new(Version::V1, Version::V2);
    case.drop_ack = false;
    let out = run(case, Policy::Rename);
    assert!(out.passed());
    assert!(!out.trace.iter().any(|line| line.contains("retrying")));
}
