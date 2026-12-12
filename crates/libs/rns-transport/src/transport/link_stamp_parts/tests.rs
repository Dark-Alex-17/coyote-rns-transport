use super::*;
use tokio::time::timeout;

fn emitting(default_link_cost: f64) -> StampPolicy {
    StampPolicy::python_1_6_2().with_default_link_cost(default_link_cost).expect("a finite cost")
}

#[test]
fn an_announced_cost_above_the_link_cost_cap_is_clamped_to_it() {
    let policy = StampPolicy::python_1_6_2();
    assert_eq!(link_request_cost(Some(100.0), &policy), Some(f64::from(LINK_COST_CAP)));
    assert_eq!(link_request_cost(Some(40.5), &policy), Some(40.0));
    assert_eq!(link_request_cost(Some(39.75), &policy), Some(39.75));
}

#[test]
fn a_destination_that_announced_no_cost_gets_the_policy_default() {
    assert_eq!(link_request_cost(None, &StampPolicy::python_1_6_2()), Some(12.5));
    assert_eq!(link_request_cost(None, &emitting(3.0)), Some(3.0));
    assert_eq!(link_request_cost(None, &emitting(0.0)), None, "a default cost of 0 is plain");
}

#[test]
fn an_announced_cost_of_zero_sends_a_plain_key() {
    assert_eq!(link_request_cost(Some(0.0), &emitting(3.0)), None);
}

#[test]
fn an_announced_cost_that_is_not_a_number_or_negative_sends_a_plain_key() {
    let policy = StampPolicy::python_1_6_2();
    assert_eq!(link_request_cost(Some(f64::NAN), &policy), None);
    assert_eq!(link_request_cost(Some(-1.0), &policy), None);
}

#[test]
fn an_infinite_announced_cost_is_clamped_to_the_link_cost_cap() {
    let policy = StampPolicy::python_1_6_2();
    assert_eq!(link_request_cost(Some(f64::INFINITY), &policy), Some(40.0));
}

#[test]
fn a_policy_that_does_not_emit_sends_a_plain_key() {
    let quiet = StampPolicy::python_1_6_2().with_emit(false);
    assert_eq!(link_request_cost(Some(12.5), &quiet), None);
    assert_eq!(link_request_cost(None, &quiet), None);
    assert_eq!(link_request_cost(Some(12.5), &StampPolicy::disabled()), None);
}

#[tokio::test]
async fn a_ground_link_key_is_a_stamp_over_its_material() {
    let destination = AddressHash::new_from_rand(OsRng);
    let material = [destination.as_slice(), &[7; 32]].concat();
    let key = ground_link_key(
        &emitting(2.0),
        &CancellationToken::new(),
        &destination,
        material.clone(),
        2.0,
        "link-key",
    )
    .await
    .expect("a cost 2 key within the timeout");
    assert!(stamp_valid(key.public_key().as_bytes(), 2.0, &material));
    assert_eq!(PublicKey::from(key.secret()), *key.public_key());
}

#[tokio::test]
async fn a_cancelled_transport_grinds_no_link_key() {
    let cancel = CancellationToken::new();
    cancel.cancel();
    let destination = AddressHash::new_from_rand(OsRng);
    let result = ground_link_key(
        &StampPolicy::python_1_6_2(),
        &cancel,
        &destination,
        [destination.as_slice(), &[7; 32]].concat(),
        f64::from(LINK_COST_CAP),
        "link-key",
    )
    .await;
    assert!(matches!(result, Err(RnsError::StampUnavailable)), "{result:?}");
}

#[tokio::test]
async fn a_dropped_owner_hands_the_destination_to_the_caller_waiting_on_it() {
    let grinds = LinkGrinds::default();
    let cancel = CancellationToken::new();
    let destination = AddressHash::new_from_rand(OsRng);
    let LinkGrindTurn::Owner(owner) = grinds.claim_or_wait(destination, &cancel).await else {
        panic!("the first caller owns the grind");
    };
    let waiter = grinds.claim_or_wait(destination, &cancel);
    tokio::pin!(waiter);
    assert!(
        timeout(Duration::from_millis(20), &mut waiter).await.is_err(),
        "a second caller waits while the grind is owned"
    );
    drop(owner);
    let turn = timeout(Duration::from_secs(1), waiter).await.expect("the waiter wakes");
    assert!(matches!(turn, LinkGrindTurn::Owner(_)), "the waiter claims the destination");
}

#[tokio::test]
async fn a_finished_grind_hands_its_outcome_to_the_waiting_caller() {
    let grinds = LinkGrinds::default();
    let cancel = CancellationToken::new();
    let destination = AddressHash::new_from_rand(OsRng);
    let LinkGrindTurn::Owner(owner) = grinds.claim_or_wait(destination, &cancel).await else {
        panic!("the first caller owns the grind");
    };
    let waiter = grinds.claim_or_wait(destination, &cancel);
    tokio::pin!(waiter);
    assert!(timeout(Duration::from_millis(20), &mut waiter).await.is_err());
    owner.finish(None);
    let turn = timeout(Duration::from_secs(1), waiter).await.expect("the waiter wakes");
    assert!(matches!(turn, LinkGrindTurn::Finished(None)));
    assert!(
        matches!(grinds.claim_or_wait(destination, &cancel).await, LinkGrindTurn::Owner(_)),
        "a finished grind leaves the destination free"
    );
}

#[tokio::test]
async fn a_waiting_caller_returns_when_the_transport_stops() {
    let grinds = LinkGrinds::default();
    let cancel = CancellationToken::new();
    let destination = AddressHash::new_from_rand(OsRng);
    let _owner = grinds.claim_or_wait(destination, &cancel).await;
    cancel.cancel();
    assert!(matches!(grinds.claim_or_wait(destination, &cancel).await, LinkGrindTurn::Cancelled));
}
