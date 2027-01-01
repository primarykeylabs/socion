use std::collections::HashSet;

use socion::World;

const FIRST_REQUEST: u64 = 868;
const ALEX_RETURNS: u64 = 1_065;
const ACCEPTANCE: u64 = 1_073;

#[test]
fn starts_at_midnight_with_fifty_distinct_strangers() {
    let world = World::demo();
    let names: HashSet<_> = world.people().iter().map(|person| person.name()).collect();

    assert_eq!(world.population(), 50);
    assert_eq!(names.len(), 50);
    assert!(names.contains("Emma"));
    assert!(names.contains("Alex"));
    assert_eq!(world.now(), 0);
    assert!(world.history().is_empty());
    assert!(!world.is_following());
}

#[test]
fn follows_the_timed_approval_story() {
    let expected = [
        (860, "Emma sees a photo by Alex."),
        (862, "Emma opens Alex's profile."),
        (865, "Emma looks at more photos by Alex."),
        (FIRST_REQUEST, "Emma sends Alex a follow request."),
        (ALEX_RETURNS, "Alex returns to the platform."),
        (1_068, "Alex notices Emma's follow request."),
        (1_070, "Alex looks at Emma's profile."),
        (ACCEPTANCE, "Alex accepts Emma's follow request."),
    ];
    let mut world = World::demo();

    for (index, (minute, description)) in expected.into_iter().enumerate() {
        world.advance_to(minute - 1).unwrap();
        assert_eq!(world.history().len(), index);
        assert!(!world.is_following());

        world.advance_to(minute).unwrap();
        assert_eq!(world.now(), minute);
        assert_eq!(world.history().len(), index + 1);
        let record = world.history().last().unwrap();
        assert_eq!(record.minute, minute);
        assert_eq!(record.event.to_string(), description);
    }

    assert!(world.is_following());
    assert!(!world.withdraw());
}

#[test]
fn withdrawing_before_alex_returns_preserves_his_visit() {
    let mut world = World::demo();
    assert!(!world.withdraw());
    world.advance_to(FIRST_REQUEST).unwrap();

    assert!(world.withdraw());
    assert!(!world.withdraw());
    world.advance_to(ACCEPTANCE).unwrap();

    assert!(!world.is_following());
    let history = world.history();
    assert_eq!(history.len(), 6);
    assert_eq!(history[4].minute, FIRST_REQUEST);
    assert_eq!(
        history[4].event.to_string(),
        "Emma withdraws her follow request to Alex."
    );
    assert_eq!(history[5].minute, ALEX_RETURNS);
    assert_eq!(
        history[5].event.to_string(),
        "Alex returns to the platform."
    );
}

#[test]
fn withdrawing_after_review_cancels_the_queued_acceptance() {
    let mut world = World::demo();
    world.advance_to(ACCEPTANCE - 1).unwrap();
    assert_eq!(world.history().len(), 7);

    assert!(world.withdraw());
    world.advance_to(ACCEPTANCE).unwrap();

    assert!(!world.is_following());
    assert_eq!(world.history().len(), 8);
    let record = world.history().last().unwrap();
    assert_eq!(record.minute, ACCEPTANCE - 1);
    assert_eq!(
        record.event.to_string(),
        "Emma withdraws her follow request to Alex."
    );
}

#[test]
fn chunked_and_repeated_advances_match_one_advance() {
    let mut single_step = World::demo();
    single_step.advance_to(1_440).unwrap();

    let mut chunks = World::demo();
    for minute in [0, 860, 860, 880, ALEX_RETURNS, 1_071, 1_440, 1_440] {
        chunks.advance_to(minute).unwrap();
    }

    assert_eq!(chunks.now(), single_step.now());
    assert_eq!(chunks.is_following(), single_step.is_following());
    assert_eq!(chunks.history(), single_step.history());
}

#[test]
fn rejects_backward_time_without_changing_state() {
    let mut world = World::demo();
    world.advance_to(FIRST_REQUEST).unwrap();
    let before = world.history().to_vec();

    let error = world.advance_to(FIRST_REQUEST - 1).unwrap_err();
    let error: &dyn std::error::Error = &error;
    assert!(error.to_string().contains("backward"));
    assert_eq!(world.now(), FIRST_REQUEST);
    assert_eq!(world.history(), before);
    assert!(!world.is_following());

    world.advance_to(ACCEPTANCE).unwrap();
    assert!(world.is_following());
}

#[test]
fn resident_ids_remain_unique_and_resolve_after_midnight() {
    let mut world = World::demo();
    let residents = world.people().to_vec();
    let ids: HashSet<_> = residents.iter().map(|person| person.id()).collect();
    assert_eq!(ids.len(), 50);

    world.advance_to(1_940).unwrap();
    for resident in residents {
        assert_eq!(world.person(resident.id()), Some(&resident));
    }
    let history = world.history().to_vec();
    assert_eq!(world.person(socion::PersonId::new(51)), None);
    assert_eq!(world.history(), history);
}
