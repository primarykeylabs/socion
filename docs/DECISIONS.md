# Engineering decisions

These decisions guide development. Check [status](STATUS.md) before relying
on a capability. The [architecture study](architecture.md) records alternatives
and the measurements that could justify a different choice.

## 001 · One continuing world

Accepted 2026-12-31. All residents share a timeline. Compare observations at
different dates within the same society. A snapshot is a recovery mechanism.
Replaying a synthetic test fixture in isolation is a correctness check.
Neither operation creates a second live society.

We give up parallel branches of the world in exchange for a clear answer to
which version of a relationship, memory or pending request is authoritative.

## 002 · Build Socion before Anthora

Accepted 2027-01-01. First study 50 synthetic residents on one machine. Begin
with a script as a test oracle, then use explicit rules and seeded choices.
Each resident owns a history. A later shared model can learn from experiences
and propose actions. The engine retains authority over visibility, legality,
timing and state transitions. Training runs outside the decision path.

This order gives the future model a measurable baseline and makes invalid
decisions, missing observations and delayed responses independently testable.

## 003 · Embed a Rust library in a small host

Accepted 2027-01-01. Use a Cargo workspace and a single local process. Keep
world logic synchronous, deterministic and independent of storage, wall clocks,
async runtimes, presentation and platform APIs. Start with concrete types and
private modules. Add a trait at a demonstrated point of variation. Evaluate
a process split only when a measured workload or failure boundary calls for it.

The planned durable host uses PostgreSQL. Evaluate SQLx for transactions,
Tokio and Axum for local control, and WebSocket updates for a React and
TypeScript dashboard. Keep Docker in the development environment when services
arrive. These are future integration choices. The demo has no service dependency.

## 004 · Separate virtual time from observation speed

Accepted 2027-01-01. A follow request can stay pending across sleep, work and
other visits. A separate observation and decision cause a response. Revalidate
the request when the decision runs. Preserve each deadline and the order of
actions when the operator changes speed. Pause freezes the world. Time spent
paused or offline creates no backlog of missed human activity.

The demo uses integer minutes and processes due actions inclusively. For now,
an external withdrawal applies at the current processed minute. A command
submitted after acceptance cannot undo it. A precedence rule for *queued*
simultaneous commands is proposed in the [race example](architecture.md#worked-example-and-race).
Test and record that contract before allowing concurrent command submission.

## 005 · Keep the initial experiment isolated

Accepted 2027-01-01. Use only synthetic data and local rules. Future platform
adapters must keep human contact opt-in, clearly disclose simulated accounts
and exclude synthetic activity from real rankings. Never route accelerated
time into a live platform. Verify the adapter with a fake service first.
