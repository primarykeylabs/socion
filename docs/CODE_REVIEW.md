# Definition of done

The lead reviews the actual diff and verifies the integrated result.
Use one short review record for these checks.

- State acceptance criteria, test command, observed red result and passing
  result. For refactors cite the preserved behavior and passing baseline.
- Check names, size limits, ownership, typed failures and module boundaries.
  Remove unnecessary abstractions. Review stale actions and equal times.
- Check regression coverage, docs and status. Verify formatting, strict
  Clippy, tests, rustdoc and diff checks with `sh scripts/check.sh`.
- Inspect dependencies, licenses, coverage and CI results before merging.
  Check staged paths and identities. Exclude private material and raw logs.
- Flag any removed test, relaxed assertion, lint exemption, coverage exclusion
  or policy change. Require explicit approval for exceptions. Never let an
  agent change its own acceptance criteria.
- Report remaining risks and the next acceptance test. Only the lead may
  integrate or publish within the authorized scope.
