# Socion

Socion is a Rust engine for simulating how a social network grows. It
starts with 50 virtual strangers. The goal is to see which relationships
form as each person decides whom to follow and when to respond.

Imagine following the same 50 people for a year. Who still talks to someone
they met on the first day? Do small groups form around shared interests?

In the [planned experiment](docs/ROADMAP.md#approved-stages), each person
will have a daily routine and remember past encounters. Everyone shares
one virtual clock. If a request arrives while someone is asleep, the
sender has all night to change their mind.

[Run the demo](#quick-start) · [How it works](#inside-the-engine) · [Roadmap](docs/ROADMAP.md)

## What works today

The prototype simulates one afternoon in the lives of Emma and Alex. Their
actions follow a script. The other 48 people are idle.

Emma sees a photo by Alex. At **14:28** she sends him a follow request.
Alex is away. By **17:50** he's back and has looked at Emma's profile.
He's due to accept at **17:53**. What if Emma withdraws at **17:51**?

Alex has already seen the request, but he can only accept it if it's still
pending. Socion checks again at 17:53. You can run both versions of the
story and see exactly where their histories diverge.

## Quick start

Install [Rust via rustup](https://rustup.rs/) and a native linker. On macOS,
the Xcode Command Line Tools include the linker. The project pins its
[Rust version](rust-toolchain.toml) and uses only the standard library.
The demo runs locally without accounts, a database or an AI service.

```sh
git clone https://github.com/primarykeylabs/socion.git
cd socion
cargo run --locked --quiet
```

Run it again with Emma's withdrawal.

```sh
cargo run --locked --quiet -- --withdraw
```

Compare the last line of each run.

| Command option | Output |
| --- | --- |
| Default | `17:53 Emma follows Alex at the end of the demo.` |
| `--withdraw` | `17:53 Emma does not follow Alex at the end of the demo.` |

Each run starts at midnight and keeps its history in memory until the
program exits. The clock jumps straight to the next event, so you can
watch the whole afternoon play out in a fraction of a second.

## Inside the engine

The [host](crates/socion-host/src/main.rs) tells the
[engine](crates/socion/src/lib.rs) how far to advance the clock. The engine
processes every action due by that minute in order. For example, you can
stop at 17:51, withdraw the request and advance two more minutes to check
the result. The clock counts minutes from midnight.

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

## Paced clock

You can also run the clock at a chosen speed. At 1,000×, the 3 hours and
25 minutes between Emma's request and Alex's reply take about 12.3 seconds.

```sh
cargo run --locked -p socion-host --example pace
```

The example prints the speed it achieved. The host finishes all due work
before checking the clock again, so a slow run can overshoot 17:53.

[PacedWorld](crates/socion-host/src/lib.rs) supports pause, 0.5×, 1×, 10×,
100× and 1,000×. Changing speed keeps the original event times. Pausing
for an hour leaves Emma and Alex at the same virtual minute when you resume.

## Project status

The [next step](docs/STATUS.md) is to track who follows whom by person ID.
When Emma follows Alex, Alex doesn't automatically follow her back.
Later, the plan is to let each person decide when to respond and to save
the world between runs.

| Read next | What it covers |
| --- | --- |
| [Current work](docs/STATUS.md) | What runs, what remains and how to verify the next change |
| [Design study](docs/architecture.md) | Lessons from Rust projects and how to test the design under load |
| [Decisions](docs/DECISIONS.md) | Why the engine comes first and how it will interact with a model |
| [Experiment plan](docs/ROADMAP.md) | Virtual time, behavior, safeguards and scaling targets |
| [Contributing](CONTRIBUTING.md) | Development setup, checks and review expectations |

Creator and lead contributor [@huseyn](https://github.com/huseyn) · A [Primary Key](https://github.com/primarykeylabs) project.
