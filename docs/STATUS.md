# Socion handoff

**2027-01-01 · v0.1 in progress · Default branch `dev`**

Implementation has started. The first runnable experiment is complete.
Host pacing is complete. Next come stable person IDs. Read [decisions](DECISIONS.md) and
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
  yet. There is no continuous control loop, persistent store, dashboard,
  platform access, model inference or training.
- [Host pacing](../README.md#paced-clock) supports pause and five rates.
  At 100×, 123 seconds covers 14:28 to 17:53 and 348 seconds covers 22:40
  to 08:20 next day. Integer half-nanoseconds carry across rate changes.
  The host catches up synchronously, so overload can delay controls.

The initial pacing test failed with E0432/E0433 before the host library
existed. All six world, five CLI and four pacing tests now pass, including
both full traces across pause, withdrawal, backward samples and overflow.
Formatting, strict Clippy and documentation checks passed. One Linux run
of the finite example achieved 999.33× at a requested 1,000× (205 virtual
minutes in 12.308 seconds). This small fixture cannot establish capacity
under sustained load.

## Next change · stable person IDs

Test that all 50 residents have distinct typed IDs that resolve to the
same residents after advancing through midnight. An unknown ID must fail
without changing history. Preserve both Emma and Alex traces.

## Following work

Introduce directed relationships, visibility checks and
per-person schedules. Add explicit choices to accept, delay, decline or
ignore a request. Record the observation, alternatives, reason and outcome
for each decision. Use that record in a future decision inspector.

Save world state, clock, pending work, sequence numbers and histories in a
single atomic transition. Test restart, duplicate commands and failed writes.
Add authenticated local controls and a read-only activity feed. Verify the
50-person experiment over days 1, 7, 30 and 365 before moving to the next
[stage](ROADMAP.md#approved-stages). Keep Anthora and live integrations out
of this milestone.
