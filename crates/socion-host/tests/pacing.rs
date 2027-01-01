use socion::World;
use socion_host::{ClockError, PacedWorld, Rate::*};
use std::time::Duration;

fn start(minute: u64) -> World {
    let mut world = World::demo();
    world
        .advance_to(minute)
        .expect("fixture starts at midnight");
    world
}

#[test]
fn hundredfold_preserves_deadlines_and_absolute_days() {
    for (from, seconds, to) in [(868, 123, 1073), (1360, 348, 1940)] {
        let mut host = PacedWorld::new(start(from), Hundred);
        host.advance(Duration::from_secs(seconds)).unwrap();
        assert_eq!(host.world().now(), to);
        assert_eq!(host.world().history(), start(to).history());
    }
}

#[test]
fn split_samples_keep_fractional_minutes() {
    let mut host = PacedWorld::new(start(0), Thousand);
    for i in 1..=60000 {
        host.advance(Duration::from_micros(i)).unwrap();
    }
    assert_eq!(host.world().now(), 1);
}

#[test]
fn pause_and_rate_changes_match_both_demo_traces() {
    for withdraw in [false, true] {
        let mut expected = start(1071);
        let mut host = PacedWorld::new(start(868), Hundred);
        host.set_rate(Duration::from_secs(120), Ten).unwrap();
        assert_eq!(host.world().now(), 1068);
        host.set_rate(Duration::from_secs(141), Paused).unwrap();
        host.advance(Duration::from_secs(500)).unwrap();
        assert_eq!(host.world().now(), 1071);
        if withdraw {
            assert!(expected.withdraw());
            assert!(host.withdraw());
        }
        expected.advance_to(1073).unwrap();
        host.set_rate(Duration::from_secs(600), Half).unwrap();
        host.set_rate(Duration::from_secs(660), Normal).unwrap();
        assert_eq!(host.world().now(), 1072);
        host.advance(Duration::from_secs(720)).unwrap();
        assert_eq!(host.world().now(), 1073);
        assert_eq!(host.world().history(), expected.history());
        assert_eq!(host.world().is_following(), expected.is_following());
    }
}

#[test]
fn rejected_samples_preserve_anchor_rate_and_remainder() {
    let mut host = PacedWorld::new(start(u64::MAX - 1), Normal);
    host.advance(Duration::from_secs(30)).unwrap();
    assert_eq!(
        host.set_rate(Duration::ZERO, Paused),
        Err(ClockError::BackwardSample)
    );
    assert_eq!(
        host.set_rate(Duration::MAX, Paused),
        Err(ClockError::Overflow)
    );
    assert_eq!(host.world().now(), u64::MAX - 1);
    host.advance(Duration::from_secs(60)).unwrap();
    assert_eq!(host.world().now(), u64::MAX);
    assert_eq!(
        PacedWorld::new(start(0), Thousand).advance(Duration::MAX),
        Err(ClockError::Overflow)
    );
}
