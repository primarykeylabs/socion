# Socion handoff

**2027-01-01 · v0.1 in progress · Default branch `dev`**

Implementation has started. The first runnable experiment is complete.
The next change is host clock pacing. Read [decisions](DECISIONS.md) and
the [virtual time examples](ROADMAP.md#virtual-time-and-responses) first.

## Working baseline

- [World](../crates/socion/src/lib.rs) starts at midnight with 50 distinct
  strangers. Two scripted residents use a single ordered queue. Equal times
  retain insertion order. Advancing through minute M includes work due at M.
  Going backwards returns an error and preserves the world.
- Emma requests a follow at 14:28. Alex returns at 17:45 and accepts at 17:53.
  A withdrawal at 17:51 invalidates the pending request ID. Alex still visits.
  His stale response cannot create a relationship.
- [CLI](../crates/socion-host/src/main.rs) runs the trace with or without
  `--withdraw`. See [both outcomes](../README.md#quick-start). The test suites
  cover world state and exact command output. Run the [checks](../CONTRIBUTING.md#development-loop).
- This is one scripted pair in memory. The other 48 people have no routines
  yet. There is no continuous loop, wall-clock pacing, persistent store,
  dashboard, platform access, model inference or training.

Verified on Linux with Rust 1.101.0. All six world tests and five CLI tests
passed, including a failing output device. Formatting, Clippy with warnings
denied and API documentation checks passed. Both CLI runs matched the trace.

## Next change · a paced clock in the host

1. Write failing tests using supplied monotonic elapsed durations. Use integer
   arithmetic with a carried remainder so repeated short advances have the
   same effect as one long advance. Cover overflow and invalid input.
2. Support pause, resume and 0.5×, 1×, 10×, 100× and 1,000×. Settle elapsed
   time at the previous rate before changing it. On resume, anchor at the
   latest sample. Ignore the interval spent paused.
3. Drive `World::advance_to` with the resulting target. Keep the fast demo
   as the default. At 100×, 123 elapsed seconds must move 14:28 to 17:53.
   At the same speed, 348 seconds must cover 22:40 to 08:20 the next day.
   Keep absolute minutes increasing across midnight.
4. Compare the full trace and final relationship against the current demo,
   including a pause before acceptance and a withdrawal during the pause
   if controls allow changes while paused. Test rate changes between events.
   Preserve deadlines and ordering. Never sleep in these tests.
5. Document the interface, measure requested versus achieved speed and
   record how the host handles overload before enabling continuous control.

## Following work

Introduce stable person IDs, directed relationships, visibility checks and
per-person schedules. Add explicit choices to accept, delay, decline or
ignore a request. Record the observation, alternatives, reason and outcome
for each decision. Use that record in a future decision inspector.

Save world state, clock, pending work, sequence numbers and histories in a
single atomic transition. Test restart, duplicate commands and failed writes.
Add authenticated local controls and a read-only activity feed. Verify the
50-person experiment over days 1, 7, 30 and 365 before moving to the next
[stage](ROADMAP.md#approved-stages). Keep Anthora and live integrations out
of this milestone.
