# Socion

**A Rust engine for studying how relationships form over time.**

[Rust 2024](rust-toolchain.toml) · [Quick start](#quick-start) · [Architecture](docs/architecture.md) · [Roadmap](docs/ROADMAP.md)

**Creator and lead contributor** [@huseyn](https://github.com/huseyn) · A [Primary Key](https://github.com/primarykeylabs) project.

Emma sends Alex a follow request at **14:28**. Alex comes back hours later,
notices the request and opens her profile. At **17:53**, he decides to accept.
What if Emma changed her mind two minutes earlier?

Socion gives each action a place on a shared virtual clock. When Alex acts,
the engine checks whether the original request is still pending. A scheduled
decision can become invalid while someone is away.

## Quick start

Install [Rust via rustup](https://rustup.rs/) and a native linker. The workspace
pins the toolchain and uses the Rust standard library with zero third-party crates.

```sh
git clone https://github.com/primarykeylabs/socion.git
cd socion
cargo run --locked --quiet
```

Run the same scenario with a withdrawal.

```sh
cargo run --locked --quiet -- --withdraw
```

| Virtual time | Default run | With `--withdraw` |
| --- | --- | --- |
| 14:20 | Emma sees a photo by Alex | Same |
| 14:28 | Emma sends a request | Same |
| 17:45 | Alex returns | Same |
| 17:50 | Alex reviews Emma's profile | Same |
| 17:51 | Request still pending | Emma withdraws the request |
| **17:53** | **Emma follows Alex** | **No connection forms** |

Both runs finish immediately. The clock advances through scheduled events
without sleeping. Every invocation starts fresh at midnight.

## Inside the engine

The [library](crates/socion/src/lib.rs) owns the world, its event queue and
the rules for changing state. The [host](crates/socion-host/src/main.rs)
chooses when to advance the world and prints its history. A test can drive
the same public API directly.

```rust
use socion::World;

let mut world = World::demo();
world.advance_to(17 * 60 + 51).unwrap();
assert!(world.withdraw());

world.advance_to(17 * 60 + 53).unwrap();
assert!(!world.is_following());
```

Run `sh scripts/check.sh` to check formatting, lint both crates, run the
tests and build the API documentation.

The [engine tests](crates/socion/tests/first_world.rs) check that advancing in
small steps produces the same history as one jump. They also cover a reversed
clock and withdrawals before and after Alex sees the request.

## Project status

**Early prototype.** The world holds 50 synthetic people. Two follow a script
and 48 are idle. State lives in memory. The demo runs locally without accounts,
a database, a GPU or an AI service.

The next experiment will vary the speed of observation while preserving the
same sequence of decisions. The wider goal is a persistent society where people
have individual schedules, memories and relationships.

| Read next | What it covers |
| --- | --- |
| [Current work](docs/STATUS.md) | What runs, what remains and how to verify the next change |
| [Design study](docs/architecture.md) | Lessons from Rust projects and how to test the design under load |
| [Decisions](docs/DECISIONS.md) | Why the engine comes first and how it will interact with a model |
| [Experiment plan](docs/ROADMAP.md) | Virtual time, behavior, safeguards and scaling targets |
| [Contributing](CONTRIBUTING.md) | Development setup, checks and review expectations |
