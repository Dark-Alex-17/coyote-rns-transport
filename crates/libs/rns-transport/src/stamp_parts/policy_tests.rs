use std::num::NonZeroUsize;
use std::time::Duration;

use super::*;

#[test]
fn python_defaults_match_rns_1_6_2() {
    let policy = StampPolicy::python_1_6_2();
    assert!(policy.enforces());
    assert!(policy.enforces_link_requests());
    assert!(policy.emits());
    assert_eq!(policy.destination_cost(), 23.5);
    assert_eq!(policy.pr_cost(), 15.8);
    assert_eq!(policy.destination_value(), 25.0);
    assert_eq!(policy.pr_value(), 15.8);
    assert_eq!(policy.default_link_cost(), 12.5);
    assert_eq!(policy.link_stamp_timeout(), Duration::from_secs(15));
    assert_eq!(policy.pr_stamp_timeout(), Duration::from_secs(15));
    assert!(policy.max_workers().get() <= MAX_WORKERS);
}

#[test]
fn disabled_turns_off_emission_and_enforcement_but_keeps_costs() {
    let policy = StampPolicy::disabled();
    assert!(!policy.enforces());
    assert!(!policy.enforces_link_requests());
    assert!(!policy.emits());
    let python = StampPolicy::python_1_6_2();
    assert_eq!(policy.destination_cost(), python.destination_cost());
    assert_eq!(policy.pr_cost(), python.pr_cost());
    assert_eq!(policy.default_link_cost(), python.default_link_cost());
}

#[test]
fn test_builds_default_to_disabled() {
    assert_eq!(StampPolicy::default(), StampPolicy::disabled());
}

#[test]
fn enforce_false_clears_both_enforcement_flags_and_keeps_emission() {
    let policy = StampPolicy::python_1_6_2().enforce(false);
    assert!(!policy.enforces());
    assert!(!policy.enforces_link_requests());
    assert!(policy.emits());

    let policy = StampPolicy::disabled().enforce(true);
    assert!(policy.enforces());
    assert!(policy.enforces_link_requests());
    assert!(!policy.emits());
}

#[test]
fn single_flag_builders_leave_the_other_flags_alone() {
    let policy = StampPolicy::python_1_6_2().with_enforce_link_requests(false);
    assert!(policy.enforces());
    assert!(!policy.enforces_link_requests());

    let policy = StampPolicy::python_1_6_2().with_emit(false);
    assert!(!policy.emits());
    assert!(policy.enforces());
}

type CostSetter = fn(StampPolicy, f64) -> Result<StampPolicy, StampPolicyError>;

const COST_SETTERS: [(&str, CostSetter, StampCostSetting); 4] = [
    ("destination_cost", StampPolicy::with_destination_cost, StampCostSetting::DestinationCost),
    ("pr_cost", StampPolicy::with_pr_cost, StampCostSetting::PathRequestCost),
    ("destination_value", StampPolicy::with_destination_value, StampCostSetting::DestinationValue),
    ("pr_value", StampPolicy::with_pr_value, StampCostSetting::PathRequestValue),
];

#[test]
fn cost_setters_reject_values_outside_the_stamp_cost_range() {
    let cap = f64::from(STAMP_COST_CAP);
    for (name, setter, expected) in COST_SETTERS {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5, cap + 0.1, 150.0] {
            let result = setter(StampPolicy::python_1_6_2(), bad);
            assert!(
                matches!(
                    result,
                    Err(StampPolicyError::InvalidCost { setting, .. }) if setting == expected
                ),
                "{name} gave {result:?} for {bad}"
            );
        }
    }
}

#[test]
fn an_invalid_cost_error_names_the_setting_and_the_value() {
    let messages = COST_SETTERS.map(|(_, setter, _)| {
        setter(StampPolicy::python_1_6_2(), 150.0).expect_err("150 is above the cap").to_string()
    });
    assert_eq!(
        messages,
        [
            "destination cost 150 is NaN or outside 0..=100",
            "path request cost 150 is NaN or outside 0..=100",
            "destination value 150 is NaN or outside 0..=100",
            "path request value 150 is NaN or outside 0..=100",
        ]
    );
}

#[test]
fn cost_setters_store_values_inside_the_range() {
    let policy = StampPolicy::python_1_6_2()
        .with_destination_cost(0.0)
        .and_then(|policy| policy.with_pr_cost(8.25))
        .and_then(|policy| policy.with_destination_value(f64::from(STAMP_COST_CAP)))
        .and_then(|policy| policy.with_pr_value(16.0))
        .unwrap();
    assert_eq!(policy.destination_cost(), 0.0);
    assert_eq!(policy.pr_cost(), 8.25);
    assert_eq!(policy.destination_value(), f64::from(STAMP_COST_CAP));
    assert_eq!(policy.pr_value(), 16.0);
}

#[test]
fn default_link_cost_clamps_like_destination_set_link_cost() {
    let set = |cost| {
        StampPolicy::python_1_6_2().with_default_link_cost(cost).unwrap().default_link_cost()
    };
    assert_eq!(set(-3.0), 0.0);
    assert_eq!(set(5.25), 5.25);
    assert_eq!(set(f64::from(LINK_COST_CAP)), f64::from(LINK_COST_CAP));
    assert_eq!(set(90.0), f64::from(LINK_COST_CAP));
}

#[test]
fn default_link_cost_rejects_non_finite_values() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let result = StampPolicy::python_1_6_2().with_default_link_cost(bad);
        assert!(matches!(result, Err(StampPolicyError::InvalidLinkCost(_))), "accepted {bad}");
    }
}

#[test]
fn stamp_timeouts_clamp_to_the_python_floor() {
    let policy = StampPolicy::python_1_6_2()
        .with_link_stamp_timeout(Duration::ZERO)
        .with_pr_stamp_timeout(Duration::from_millis(1));
    assert_eq!(policy.link_stamp_timeout(), MIN_STAMP_TIMEOUT);
    assert_eq!(policy.pr_stamp_timeout(), MIN_STAMP_TIMEOUT);

    let policy = StampPolicy::python_1_6_2()
        .with_link_stamp_timeout(Duration::from_secs(3))
        .with_pr_stamp_timeout(Duration::from_secs(4));
    assert_eq!(policy.link_stamp_timeout(), Duration::from_secs(3));
    assert_eq!(policy.pr_stamp_timeout(), Duration::from_secs(4));
}

#[test]
fn max_workers_clamps_like_grind_options() {
    let policy = StampPolicy::python_1_6_2().with_max_workers(0);
    assert_eq!(policy.max_workers(), NonZeroUsize::MIN);
    let policy = StampPolicy::python_1_6_2().with_max_workers(MAX_WORKERS + 1);
    assert_eq!(policy.max_workers().get(), MAX_WORKERS);
    let policy = StampPolicy::python_1_6_2().with_max_workers(3);
    assert_eq!(policy.max_workers().get(), 3);
}
