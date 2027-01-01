# Test loop

List observable cases first. Pick one and repeat for each behavior or fix.

1. Red. Write a focused public behavior test. Run it and record the command
   and expected failure. A missing API can establish the first failure.
   Rule out environment failures before implementation.
2. Green. Make the smallest correct change and rerun that test.
3. Refactor. Improve names and boundaries while keeping the test green.
   For behavior-preserving changes, establish passing characterization
   tests first. Do not manufacture failures.
4. Verify. Run `sh scripts/check.sh` before handoff or integration.
   Record the evidence once in the review. Keep raw logs out of Git.

During editing run a single test, for example
`cargo test -p socion --test first_world resident_ids`.
Use unit tests for isolated rules, integration tests for transitions and
CLI tests for complete outcomes. Preserve regression fixtures. Exercise
boundary values, invalid inputs, determinism and failure atomicity.
Compare split and single advances across varied inputs. Inject durations.
Never sleep in tests. Measure speed separately with the pace example.
Add crash, retry and recovery tests with storage.

Cover every critical invariant directly, including stale work, ordering,
pause, speed changes, unknown IDs and backward time. Line coverage cannot
prove these properties. CI runs `sh scripts/coverage.sh` separately.
Minimum line coverage is 95% for socion, 85% for socion-host and 90% overall.
Install llvm-tools-preview through rustup and cargo-llvm-cov 0.9.4 with
`cargo install cargo-llvm-cov --version 0.9.4 --locked` for local reproduction.

CI also runs `cargo machete crates` and `cargo deny check` using cargo-machete
0.10.1 and cargo-deny 0.22.3. No external license is approved yet. Review
the first dependency before adding a license. Tool downloads and advisory
updates require network access. Report unavailable tools or stale data
separately from code failures. These tools add no runtime dependency.
