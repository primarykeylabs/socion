# Contributing to Socion

Start with the [two demo runs](README.md#quick-start). The difference in
their last two minutes is a useful test of any change to the scheduler.

## Development loop

1. Branch from the latest `dev`. Keep the change focused on one behavior.
2. Write the smallest test that reproduces the problem through a public API.
   Name the input, the decision time and the expected outcome.
3. Run the test before and after the change. Keep assertions on observable
   state, history and errors. Use an injected clock for elapsed time.
4. Run the workspace checks below. Cargo defaults to the host for `cargo run`,
   so use `--workspace` to include the library tests.
5. Open a pull request against `dev`. Describe the behavior, the evidence
   and any effect on ordering, recovery, compatibility or data retention.

Follow the [coding standards](docs/CODING_STANDARDS.md),
[architecture rules](docs/ARCHITECTURE_RULES.md), [test loop](docs/TESTING.md)
and [review checklist](docs/CODE_REVIEW.md). Use the same command as CI.

```sh
sh scripts/check.sh
```

For a shorter loop, use `cargo test -p socion --test first_world` or
`cargo test -p socion-host --test cli`. Run `cargo doc -p socion --open`
to inspect the library API. VS Code users can install the recommended
extensions when opening the repository root.

## What to include

- For a bug report, share the revision, Rust version, command and smallest
  synthetic timeline that reproduces the issue. Remove identifiers and
  machine-specific paths from logs.
- For a design change, document the invariant at risk, the alternatives and
  the test that distinguishes them. Measure performance on a fixed input
  before introducing concurrency or a new service.
- For a dependency change, explain the need, review maintenance and licensing,
  and include the lockfile update. Both crates currently use safe Rust only.
- Check generated changes as carefully as handwritten changes. Credit actual
  contributors and describe significant use of automation in the review.

Use fictional data. Keep credentials, personal media, private research,
local profiles and production integrations out of submissions. Report a
security issue privately to the maintainers before publishing details.
