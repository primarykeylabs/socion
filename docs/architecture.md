# Designing a Rust engine that can grow

[Overview](../README.md) · [Socion design](#5-applying-the-design-to-socion) · [Validation](#6-how-to-know-the-architecture-works)

The workspace implements the first end-to-end example. This document explains
the design choices and the evidence required to take later steps. See the
[current implementation](STATUS.md) for the exact boundary.

**Recommendation.** Start with a Rust library whose public operations make
sense to a second caller. A small executable supplies resources, runs the
library and handles failures. Keep a single deployment until a measured
constraint justifies a process boundary. Start with a concrete workload
and name the guarantees that an optimization must preserve.

## 1. What an engine should own

An engine accepts inputs, performs a repeatable class of work under rules
and returns outcomes. The host decides when to run it, how much work to
allow and where inputs and outputs travel. Define these responsibilities
before choosing a framework.

| Workload | Unit of work | Guarantee to protect | First design to try |
| --- | --- | --- | --- |
| Search | A stream of bytes | Matches and offsets stay correct across buffer boundaries | Streaming reader, matcher and result sink |
| Query processing | A plan over batches | Equivalent plans preserve the requested semantics | Validated operations and physical operators |
| Language tooling | A query at a source revision | An editor action cannot combine incompatible revisions | Immutable views and invalidated derived results |
| Rendering | A frame | The frame meets its deadline with a consistent input view | Frame stages and parallel work with declared dependencies |
| Storage | A transaction | Acknowledged changes survive the promised failures | Explicit commit point and recovery procedure |
| Social simulation | A timed decision in one world | Speed, pauses and retries preserve causal order | Ordered events and a single authoritative update path |

A search engine does not need a world clock. A database cannot drop a
committed result as if it were a missed animation frame. A reusable design
keeps ownership, inputs, outputs, resource limits and failure behavior
explicit. The execution algorithm follows the workload.

## 2. Evidence from Rust systems

These projects illustrate different design choices. Selection criteria
were observable module boundaries, extension mechanisms, failure handling
and a concrete lesson that can be checked against published code or design
notes. No head-to-head performance ranking is implied.

| System and primary evidence | What the design does | What to borrow and where to stop |
| --- | --- | --- |
| [ripgrep searcher source](https://github.com/BurntSushi/ripgrep/blob/master/crates/searcher/src/lib.rs) and [matcher source](https://github.com/BurntSushi/ripgrep/blob/master/crates/matcher/src/lib.rs) | The searcher handles input traversal, a matcher identifies matches and a sink receives results. | Give each collaborator a narrow job. A second output format should leave the search algorithm untouched. Avoid a trait for every private helper. |
| [rust-analyzer design](https://rust-analyzer.github.io/book/contributing/architecture.html) and [IDE source](https://github.com/rust-lang/rust-analyzer/blob/master/crates/ide/src/lib.rs) | The syntax layer has limited dependencies. A host manages changes and exposes snapshots for analysis. Outstanding work may be cancelled. | Document dependencies a module must never acquire. Let readers use a consistent revision. Durable mutations need stronger guarantees than cancellable IDE queries. |
| [Wasmtime Engine](https://docs.wasmtime.dev/api/wasmtime/struct.Engine.html), [Module](https://docs.wasmtime.dev/api/wasmtime/struct.Module.html) and [Store](https://docs.wasmtime.dev/api/wasmtime/struct.Store.html) | Configuration, prepared code and mutable execution resources have distinct lifetimes. | Validate configuration once. Scope temporary data to a job. A long-running application needs a policy for releasing temporary resources. A compiler or guest runtime would add unnecessary complexity here. |
| [Apache DataFusion operator example](https://datafusion.apache.org/library-user-guide/extending-operators.html) | A custom TopK operation needs both a logical representation and a route to executable work. | Validate the full path when registering an extension. Test it against a simple equivalent. Add a separate planning layer only when meaningful alternative strategies exist. |
| [Bevy plugin source](https://github.com/bevyengine/bevy/blob/main/crates/bevy_app/src/plugin.rs) | Plugins configure an application and have a defined setup lifecycle. | Compose trusted extensions during startup. Validate prerequisites and duplicates before accepting work. Adopting this principle does not require Bevy's world model. |
| [Tokio channels](https://tokio.rs/tokio/tutorial/channels) and [scheduler study](https://tokio.rs/blog/2019-10-scheduler) | A task can own a resource while callers send bounded messages. The scheduler study checks effects on applications as well as microbenchmarks. | Use a queue when the host needs asynchronous coordination. Keep direct calls for an embedded client. Benchmark the entire operation as well as its busiest loop. |
| [Firecracker design](https://github.com/firecracker-microvm/firecracker/blob/main/docs/design.md#internal-architecture) | Control requests and VM execution have separate responsibilities. | Keep administration and slow observers off the processing path. A library with a local panel does not require VM-level isolation. |
| [rustc query system](https://rustc-dev-guide.rust-lang.org/query.html) | The compiler computes values on demand and tracks dependencies for reuse. | Cache a costly derived view only after measuring reuse and identifying everything that invalidates the result. Budget for cache memory. |
| [TiKV Multi-Raft design](https://tikv.org/deep-dive/scalability/multi-raft/) | The design groups work for multiple replicated partitions and batches writes. | Partition around invariants and amortize fixed costs. Require a real replication or isolation need before taking on distributed coordination. |

## 3. The proposed shape

Use a [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html)
with two packages at first. Enforce the important dependency direction with
the compiler. Keep less stable divisions as private modules. The diagram
shows source dependencies. Data can flow both ways through values.

```text
                 engine-host (binary)
                 /         |          \
       transport      persistence    runtime
       HTTP / CLI      PostgreSQL     scheduling
                 \         |          /
                   engine (library)
                  public operations
                  private rules and state
                  algorithms and types

       test harness  ──────► engine
       second host   ──────► engine
```

| Responsibility | Owns | Must be able to do without |
| --- | --- | --- |
| Engine library | Validated values, rules, transitions, algorithm, budgets and typed outcomes | Network, database driver, browser, process globals, real time in deterministic computations |
| Host | Startup, credentials, authentication, authorization at entry, resource limits, clock source, retries and shutdown | Reimplementing domain decisions |
| Persistence module | Transactions, stored versions, migration and readback | Deciding which business actions are valid |
| Presentation | Views, filters, controls and reconnect handling | Writing to engine memory or database tables |

**The first architectural test** is a plain Rust test that calls the public
library with in-memory input. It should compile and run with the host absent.
A second test runs the same example through the actual host. Compare
observable results and document any difference in durability or delivery.

### Public API and ownership

- Define the smallest useful operation. A byte scanner may expose a streaming
  search. A stateful system may expose validation, planning a change and
  applying an already committed change. Give each operation an explicit
  answer for errors, partial results, cancellation and ownership of buffers.
- Use distinct types for unrelated IDs, units and revisions. Check invalid
  input at construction. Expose private fields through purposeful methods.
  Model a closed set of states with an enum. Use exhaustive matching inside
  the library. Consider non-exhaustive public types when external callers
  must tolerate future variants.
- Let a caller with exclusive access use an ordinary mutable reference.
  Borrow immutable data for short reads. Share an immutable resource only
  when it really has simultaneous owners. A single authority for each rule
  can coexist with many readers and parallel computations.
- Keep error categories useful to the caller. Invalid input needs correction.
  A stale revision needs a fresh view. A busy engine needs a retry policy.
  An internal invariant violation stops the affected operation and preserves
  diagnostic context. No user-supplied input should require a panic.
- Keep in-memory types, storage formats and public messages independently
  versioned. Test old data and old clients before removing support. Review
  the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/future-proofing.html)
  and [Cargo compatibility rules](https://doc.rust-lang.org/cargo/reference/semver.html)
  before exposing new public items. Record the minimum Rust version.

### How to extend it

| Need | Smallest suitable mechanism | Cost or constraint |
| --- | --- | --- |
| Tune a threshold or a schedule | Validated, versioned configuration | Reject impossible combinations before startup |
| Add one known operation | A module, typed variant and tests | Host mapping and data migrations may also change |
| Swap a proven algorithm | A narrow Rust trait or a function, selected by the host | Define equivalence, errors, cancellation, budgets and input lifetime |
| Make a module independently reusable | A separate crate with an explicit dependency contract | Adds a compatibility surface and build overhead |
| Run untrusted third-party code | Evaluate a restricted Wasm guest or isolated process with explicit capabilities | Costs include data transfer, resource accounting, sandbox review and versioning |

Prefer concrete types until two real implementations or a hard boundary
justify abstraction. Choose generics where static dispatch pays for itself
and a trait object where runtime selection is valuable. Native Rust shared
libraries cannot assume a stable [Rust ABI](https://doc.rust-lang.org/reference/items/external-blocks.html).
Compile trusted extensions into the first release. Keep any future external
protocol narrow and versioned.

**Example outside Socion.** A search library gains JSON output. The host
registers a result sink, defines what happens when the writer fills up and
tests empty output, cancellation and a partial write. The matcher's test
suite and input traversal remain unchanged. If JSON output requires editing
the matching algorithm, reconsider the boundary.

## 4. Execution, load and recovery

### Choose the execution model by measuring work

| Approach | Strong fit | Failure to watch |
| --- | --- | --- |
| Direct synchronous call | A small operation with a caller that owns the state | Long calls can monopolize the caller |
| Owner task with bounded input | Many producers share one ordered resource | A slow command holds up unrelated callers |
| Worker pool | Expensive independent calculations on immutable inputs | Stale proposals, oversubscription, copying and reordering |
| Staged streaming pipeline | Large inputs that can be processed incrementally | Slow consumers, partial output and cancellation across stages |
| Partitioned service | Independent ownership or failure domains verified under load | Coordination, retries and consistency across partitions |

Start with ordinary functions. Use Tokio for network and database waits in
the host. If a calculation consumes the executor, limit its concurrency and
give it a separate worker pool when measurements warrant one. Tokio explains
the [limits of cancelling blocking jobs](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html).
Check cancellation between bounded units of CPU work. If a result arrives
late, validate the input revision before using it.

Bound bytes as well as item counts. Bound producers waiting for admission,
workers, and retained snapshots. Record queue time separately from execution
time. Reject excessive work before accepting responsibility for it. Reserve
capacity for control commands. A full dashboard buffer can replace an older
view with the newest complete view. A durable command must keep its outcome
even when the client disconnects.

On shutdown, stop admitting work, finish or abort uncommitted units, record
progress, release resources and close subscribers. On restart verify storage
and configuration compatibility before becoming ready. Define the behavior
of partially produced outputs for each engine. A streamed export can use a
temporary file followed by publication, while an interactive search can
explicitly mark partial results.

### Persist only what the product promises

For durable state, start with current records, a command receipt and an
append-only history of important outcomes. Full event sourcing requires
that every supported state be reconstructible from history alone. Adopt it
only when replay is a product requirement worth the migration, verification
and recovery costs. A normal read-only search needs neither scheme.

For a durable command use this sequence.

1. Authenticate, authorize and validate size and shape at the host. Accept
   a caller-scoped request ID. Reject reuse with a different payload.
2. Read a coherent revision. Ask the library to propose a change without
   publishing effects. Revalidate permissions, state and deadlines at the
   authoritative update boundary.
3. Persist the revision change, outcome, pending work and receipt in
   [one transaction](https://www.postgresql.org/docs/current/tutorial-transactions.html).
   Use a uniqueness constraint and an expected revision or appropriate
   locks. On conflict reload before deciding again.
4. Publish a new view only after commit. If the process stops in between,
   recover from the committed state. If the reply is lost, retry with the
   same ID and return the recorded result subject to the caller's access.
   A timeout alone gives no evidence that the write failed.
5. When an external effect becomes necessary, persist a delivery record in
   the same transaction. Deliver later with a stable ID. Expect retries and
   require deduplication at the receiver or a reconciliation procedure.

### Operational and security boundaries

Treat an embedded Rust extension as fully trusted. Limit file and network
access at the process boundary. Use safe Rust in the core. Start with
`forbid(unsafe_code)` for project-owned engine logic. Isolate any later
exception inside a small reviewed component with written safety invariants
and a safe interface. Review third-party dependencies separately.

Use explicit timeouts, input limits and separate read and control permissions.
Keep credentials in the host. Log request IDs, revisions, categories and
latencies through [structured tracing](https://docs.rs/tracing/latest/tracing/).
Exclude private payloads and secrets. Keep durable audit data distinct from
short-lived diagnostic logs. Limit retention and avoid putting a unique
user or request ID into metric labels.

## 5. Applying the design to Socion

Keep one logical world with a durable history. The initial local experiment
has no platform credentials or external effects. The table describes where
code can move as the two crates grow. Introduce modules when they have work
to do.

| Proposed location | Responsibility |
| --- | --- |
| `crates/socion/src/lib.rs` | Narrow entry points, typed commands, read views and errors |
| `crates/socion/src/world/` | People, directional relationships, permissions and state transitions |
| `crates/socion/src/time/` | Virtual time, ordered pending work and expiry |
| `crates/socion/src/behavior/` | Observations, rules, probability choices and reasons |
| `crates/socion-host/src/` | Clock pacing, command admission, single writer, PostgreSQL, CLI and HTTP/WebSocket endpoints |
| `dashboard/` | React and TypeScript controls, activity, graph and selected history |
| `scenarios/` and `benches/` | Synthetic traces, expected outcomes and repeatable workloads |

This is an illustrative directory map. Create a module when behavior
exists to put inside it. The first two crates keep host dependencies out of
the engine. Social rules belong to the Socion library. Platform-specific
rules belong behind a later adapter. Extract a general scheduling library
only if another workload actually needs it.

### Three independent concerns

- **What happens.** A behavior rule receives a limited observation, legal
  choices and explicit random input. It returns a proposed action, timing
  and a reason. The world validates the action. Starting with fixed rules
  allows comparison with an Anthora proposal later. The model never commits
  state or receives a database connection.
- **When it happens.** Represent virtual time in integer units. Order scheduled
  work by due time, explicit precedence and a persisted sequence number.
  A [min-priority queue](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html)
  is a candidate for the in-memory index. Rebuild it from durable pending work.
  Within a timestamp, require a terminating chain of internal steps. Schedule
  each new human-like response for a distinct decision point.
- **How fast we observe it.** A monotonic host clock maps elapsed real time
  to a target virtual time. On a speed change, anchor the mapping at the
  current processed instant and apply the new rate going forward. Stop the
  clock at a committed boundary on pause. Resume there without counting the
  pause or process downtime. Never skip an event to achieve a requested rate.
  Report requested and achieved speed separately.

### Worked example and race

The following times use the [approved follow example](ROADMAP.md#virtual-time-and-responses).
The tie-breaking rule below is a proposed product policy.

```text
14:28    Emma sends request R. Store pending R and schedule future work.
17:48    Alex sees R. His rules schedule a later decision.
17:50    Alex opens Emma's profile. R is still pending.
17:53    The engine evaluates R again using the current world.
         ├─ R is pending, access is valid and Alex accepts
         │    Commit one connection, retire R, publish the new revision.
         └─ R was withdrawn, declined, blocked or expired
              Retire stale work and record the reason. No connection.
```

Suppose withdrawal and acceptance are both queued for 17:53 before that
instant is processed. Give withdrawal precedence, then use sequence order
for equal priorities. Reject a late attempt to backdate a command into a
committed instant. At an invitation deadline, define validity as strictly
before the expiry time. A delayed job references the original request ID
so it cannot accept a newer request between the same people.

At 14:28, the remaining 205 virtual minutes until 17:53 take 123 real
seconds at 100× if capacity permits. At 1× the same sequence takes 3 hours
25 minutes. Switching speeds changes the wait for an observer. The times
of stored actions and their order stay intact.

### How a future change would work

**Adding Anthora.** Keep a simple behavior implementation as a reference.
Add a second implementation when the model exists. Both receive the same
permitted observations. A model timeout or invalid proposal uses a declared
fallback recorded with its reason. Record the model revision and returned
choice. Training, retries and remote calls stay outside the state update.
To revert, select the known rule implementation for subsequent decisions.
Historical decisions keep their recorded origin.

**Changing the dashboard.** Replace the graph renderer or attach a CLI to
the same read interface. A slow panel can receive a fresh complete view
at a new revision instead of replaying an unbounded backlog. Show which
revision is displayed. Validate the expected revision on mutating controls.
For a local browser, bind to loopback, check the WebSocket origin and require
an authenticated control session. Keep remote exposure disabled by default.

**Adding fotove.** Define the first adapter using a fake platform, including
duplicates, revoked access and unavailable targets. Only a later approved
integration may contact real users. Keep the three interaction directions
independently controlled. Require consent and visible AI disclosure. Prevent
synthetic results from affecting real rankings. A live adapter must refuse
accelerated execution even if a dashboard command tries to enable it.

## 6. How to know the architecture works

### Correctness and reproducibility

Distinguish restoring committed outcomes from recalculating them. The
first requires durable state, pending work and compatible readers. The
second also requires deterministic order, versioned rules, starting state,
random input and all external observations. Save the algorithm identity and
stream state or record the actual draws. A seed alone cannot guarantee
portable results across [StdRng versions](https://docs.rs/rand/latest/rand/rngs/struct.StdRng.html).
Keep a stable ordering for equal priorities and avoid depending on hash
table iteration. For future model calls record the output when exact
recalculation is unavailable.

Run checks against isolated fixtures. They do not create alternate timelines
for the persistent world.

| Check | Required observation |
| --- | --- |
| Public interface | A second caller can run an example without importing host internals |
| Dependency direction | Building the library alone requires no database, server or UI runtime |
| Reference behavior | For the same ordered input, a simple implementation and an optimized one agree on defined results |
| Speed independence | Fixed virtual-time inputs at 0.5×, 1×, 10×, 100× and 1,000× produce the same ordered outcomes, excluding real-time diagnostics |
| Restart | A pending decision survives a pause and process restart without disappearing or firing twice |
| Uncertain commit | Fail before commit and after commit before reply. Retry the same request. At most one durable effect exists and a committed result is recoverable |
| Contention | Concurrent acceptance, withdrawal and expiry honor the specified order. Reusing an ID with a changed body fails |
| Overload | Slow consumers cannot exhaust memory or stop pause and shutdown commands |
| Compatibility | An older fixture loads through a tested upgrade. An incompatible binary refuses to write before modifying data |
| Isolation | An offline run performs no external writes even with malformed configuration or stale delivery records |

Proposed checks for a future Rust workspace include formatting, Clippy,
unit tests, documentation examples, integration tests, permission checks,
dependency and license review, and a release-mode benchmark suite. Test
supported feature combinations and the oldest supported compiler. Use
generated operation sequences for state invariants. Add [Loom](https://docs.rs/loom/latest/loom/)
for small synchronization protocols if custom concurrency appears. Use
[fuzz testing](https://docs.wasmtime.dev/contributing-fuzzing.html) for
parsers and untrusted inputs. Save minimized failures as regressions.

### Capacity model

The [project estimate](ROADMAP.md#data-growth-and-retention)
assumes 20 interactions per person per virtual day. With a steady load,
the mean interactions per real second equal population × 20 × speed ÷ 86,400.

| People | Per virtual day | At 1× | At 100× | At 1,000× |
| ---: | ---: | ---: | ---: | ---: |
| 50 | 1,000 | 0.012/s | 1.16/s | 11.57/s |
| 1,000 | 20,000 | 0.231/s | 23.15/s | 231.48/s |
| 10,000 | 200,000 | 2.315/s | 231.48/s | 2,314.81/s |

These are average **logical interactions**. One visit can require several
decisions, reads, writes and notifications. The busiest hour can exceed
the mean. The arithmetic gives a workload to test, with no implication that
the hardware has achieved these speeds.

Measure in three passes on the same recorded input. First use the core
alone, then add durable commits, then attach both a fast and a stalled
dashboard. Record CPU, peak memory, allocation rate, queue depth in items
and bytes, median and p99 queue delay, commit latency, throughput, restart
time and achieved virtual speed. Report machine, build, dataset, duration,
warm-up and repeat variation. Include an idle period, a burst of simultaneous
requests, a long history and recovery under load. Assess behavior separately
from throughput.

### When to change architecture

| Observed problem | First response | Evidence needed for the larger step |
| --- | --- | --- |
| Most people are inactive | Schedule due work only | Try a different queue if profiles show scheduling dominates |
| Dense updates dominate CPU | Improve data layout and batch independent calculations | Compare an entity-component system on the same trace before adopting it |
| Repeating an expensive computation | Measure reuse and cache by revision with eviction | Add dependency tracking only if coarse invalidation wastes substantial work |
| Storage limits progress | Inspect queries, indexes, write sizes and transaction duration | Batch commits only with an explicit latency bound and unchanged recovery guarantees |
| Readers compete with writes | Publish immutable, versioned views and limit updates | Add read replicas or projections only with a defined staleness budget |
| An optional component crashes or needs special hardware | Bound its work and isolate failures | Extract a process when the failure or resource boundary justifies transport and operations |
| One writer cannot meet the agreed target | Move independent calculations out of the commit path and measure again | Partition only with a defined ordering and recovery protocol for cross-partition actions |

### Delivery order

1. Write down the first observable behavior and a failure trace. Decide
   timestamp ties, response validity and recovery expectations. Record
   consequential decisions and rejected alternatives before build.
2. Build one complete, tiny workflow through the public library. Exercise it
   from a command line and a test. Keep the simplest implementation as an
   oracle for later optimizations.
3. Add persistence, recovery and the authenticated control panel. Verify
   the 50-person experiment, variable schedules and restart behavior before
   scaling. Measure on the reference machine before proposing upgrades.
4. For an upgrade, first add compatible readers and storage, migrate a copy,
   test restart and rollback, then enable new writes. Keep a compatible
   recovery build. If old readers cannot interpret new data, fence them out.
5. Reassess at the [approved milestones](ROADMAP.md#approved-stages).
   A new dependency or service must solve a measured problem or a documented
   operational constraint. Keep at least one test that proves its benefit.

Core performance, realistic response
distributions, acceptable pause latency, retention and recovery time remain
unmeasured.
