use interleave_lab::orders::{CASES, Scenario, matrix};
use std::collections::BTreeMap;

#[test]
fn ids_are_unique_and_independent_of_enumeration_order() {
    let mut cases: Vec<_> = matrix().collect();
    let map = |cases: &[Scenario]| {
        cases
            .iter()
            .map(|case| (case.id(), *case))
            .collect::<BTreeMap<_, _>>()
    };
    let original = map(&cases);
    assert_eq!(original.len(), 112);
    cases.reverse();
    assert_eq!(map(&cases), original);
    for (id, case) in original {
        assert_eq!(Scenario::from_id(&id), Some(case));
    }
}

#[test]
fn canonical_ids_pin_both_directions_and_ack_states() {
    assert_eq!(
        CASES.map(|(_, case)| case.id()),
        [
            "v1-v1-t3-ab-lost",
            "v2-v2-t3-ab-lost",
            "v1-v2-t3-ab-lost",
            "v2-v1-t3-ab-lost"
        ]
    );
    let mut case = CASES[3].1;
    case.drop_ack = false;
    case.switch_at = u64::MAX;
    let id = "v2-v1-t18446744073709551615-ab-ack";
    assert_eq!(case.id(), id);
    assert_eq!(Scenario::from_id(id), Some(case));
}

#[test]
fn invalid_or_ambiguous_ids_are_rejected() {
    for id in [
        "",
        "v1-v2-t3-ab",
        "v1-v2-t3-ab-lost-extra",
        "v1-v2-t03-ab-lost",
        "v1-v2-t+3-ab-ack",
        "v1-v2-t18446744073709551616-ab-lost",
        "v3-v2-t3-ab-lost",
        "v1-v2-t3-ac-ack",
        "v1-v2-t3-אב-ack",
        "v1-v2-t3-aa-delivered",
        "v1-v2-t3-b-ack",
    ] {
        assert_eq!(Scenario::from_id(id), None, "{id}");
    }
}
