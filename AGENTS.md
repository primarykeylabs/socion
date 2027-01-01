# Working on Socion

This is an independent Rust project. Work from this repository root. A fresh
session can continue without access to any other project or prior conversation.

## Required for every agent and subagent

Read the [coding standards](docs/CODING_STANDARDS.md),
[architecture rules](docs/ARCHITECTURE_RULES.md), [TDD loop](docs/TESTING.md)
and [review checklist](docs/CODE_REVIEW.md) once at task start. Follow them
throughout. Refresh changed rules after integration. Include these obligations
and the assigned scope in every delegation. Verify branch, base and acceptance
criteria before edits. Report red and green evidence, checks and limitations.
The lead independently reviews the diff and runs the integrated checks.
Never relax policy or bypass checks to finish a task. Use focused tests while
editing and run `sh scripts/check.sh` at handoff. Leave coverage and dependency
scans to parallel CI unless the change needs a local run.

## Start a session

1. Read [status](docs/STATUS.md) for the working baseline and next acceptance
   tests. Read [decisions](docs/DECISIONS.md) for settled scope. If present
   in a trusted local checkout, `.local/OWNER.md` holds private working
   preferences. Never copy its contents into a commit or a public report.
2. Inspect `git status -sb`, `git worktree list` and `git log -5 --oneline`.
   Compare `HEAD` with live `origin/dev` when connected. Preserve uncommitted
   work and inspect incoming changes before integrating. Use a fast-forward
   for a clean checkout that is simply behind.
3. Read the matching [roadmap](docs/ROADMAP.md) section and the relevant
   [architecture study](docs/architecture.md) sections. Check actual code
   and tests before making claims. Earlier research is background material.
4. Implementation is authorized. When asked to continue, pick up the next
   incomplete behavior in status. Explain the change and its observable
   outcome briefly. Resolve routine implementation details independently.
   Report genuine blockers and consequential product choices clearly.

## System boundaries

- Socion comes first. One local society, one forward-moving timeline, 50
  synthetic people in v0.1. Preserve the Emma and Alex trace as a regression
  fixture while introducing independent behavior. A fresh test fixture
  must never fork the authoritative world.
- Keep state transitions in `crates/socion`. Use typed identifiers and
  errors, explicit input, stable ordering and read-only views. Keep private
  fields private. Introduce modules when responsibilities diverge and crates
  when dependencies or real consumers justify a boundary.
- Keep clock pacing, CLI, future storage, networking and telemetry in
  `crates/socion-host`. No wall clock, sleeping, ambient randomness, network,
  database or platform-specific calls inside a transition. Keep unsafe code
  forbidden. Document any new dependency and its failure modes.
- Revalidate identifiers, permissions, expiry and prior state before applying
  delayed work. Define equal-time precedence explicitly. Use bounded queues,
  deterministic sequence numbers and a single commit authority. Parallel
  workers may propose results against a revision. Recheck before commit.
- Persist affected state, time, pending work and history together when storage
  is added. Cover retries, crash boundaries and recovery. Record rule and
  model revisions and stochastic inputs needed to explain a decision.
- Keep Anthora training, real accounts, live platform integration, paid AI
  services and infrastructure deployment out of the initial milestone.
  Use synthetic fixtures. Never read credential stores or environment files.
  Keep raw logs and private data outside Git.

## Work and verification

- Write code, tests and project documents in English. Explain technical
  decisions plainly with a concrete example, a trade-off and a way to test it.
- For parallel work, give each specialist a dedicated branch, worktree and
  file scope. Verify both checkout and base before work. Monitor independent
  tasks, handle failures promptly and review any proposed changes before
  integration. One lead owns integration and publication.
- Start with a test that fails for the intended reason. Record the failure,
  make the smallest correct change, then run the focused test and the
  [workspace checks](CONTRIBUTING.md#development-loop). Inspect exit codes.
  Never hide a failure by disabling a check or weakening an assertion.
- Keep changes scoped. Run `git diff --check` and inspect staged files and
  identities before publishing. Use `dev` as the integration branch.
  Respect existing authorship, avoid force pushes and preserve local work.
  Public changes must contain no private notes, raw transcripts or secrets.
- At handoff update [status](docs/STATUS.md) with actual behavior, evidence,
  limitations and the next acceptance test. Record durable scope changes
  in [decisions](docs/DECISIONS.md). Keep plans and observed results distinct.
