# Socion handoff

**2027-01-01 · v0.1 in progress · Default branch `dev`**

Implementation has started. The first runnable experiment is complete.
Host pacing and resident IDs are complete. Read [decisions](DECISIONS.md) and
the [virtual time examples](ROADMAP.md#virtual-time-and-responses) first.

The owner approved the [deployment plan](ROADMAP.md#approved-stages)
on 2027-01-01. Local fotove tests start in v0.2. Continuous server operation
is planned for v1.0. The adapter and deployment are still pending.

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
existed. All seven world, five CLI and four pacing tests now pass, including
both full traces across pause, withdrawal, backward samples and overflow.
Formatting, strict Clippy and documentation checks passed. One Linux run
of the finite example achieved 999.33× at a requested 1,000× (205 virtual
minutes in 12.308 seconds). This small fixture cannot establish capacity
under sustained load.

## Engineering checks and resident identity

All 50 demo residents have distinct typed IDs assigned from 1 in fixture
order. Lookup returns None for unknown IDs. The resident_ids test first
failed with E0433 and E0599, then passed across midnight. IDs are stable
within this in-memory world. Reordering a new fixture can reassign them.

The [standards](CODING_STANDARDS.md) apply to every agent. The original
356-line engine exceeded 300 lines. Clippy found long formatting and action
handlers. Person and event now have separate modules. A synthetic 301-line
file failed the production check and passed the integration test limit.
All 16 tests passed locally. Linux line coverage measured 100% for socion,
92.78% for socion-host and 97.11% overall. Dependency checks passed.
Use [focused tests](TESTING.md) while editing. The CI workflow separates
verification, coverage and dependency checks.

## Next change · directed relationships

After acceptance, query Emma to Alex by ID and verify the reverse direction
remains absent. Withdrawal must leave both directions absent. Reject unknown
IDs without mutating the world. Keep the existing demo output.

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
