# Rust standards

Use Rust 2024 and the pinned toolchain. Apply these limits to every change.
Run `cargo fmt --all` and `sh scripts/check.sh`. Follow the
[Rust style guide](https://doc.rust-lang.org/style-guide/) and
[API guidelines](https://rust-lang.github.io/api-guidelines/checklist.html).

| Measure | Target | Maximum |
| --- | --- | --- |
| Production file, including examples | 100–200 lines | 300 |
| Integration test file | 150–250 lines | 400 |
| Function | 5–20 lines | 40 |
| Integration test function | 10–30 lines | 50 |
| Line | 80 characters | 100 |
| Parameters | 1–3 | 5 |
| Nested blocks | 1–2 | 3 |
| Cognitive complexity | 10 or less | 15 |

Shorter code is welcome. Count physical file lines including comments and
blanks. Clippy measures functions, arguments, nesting and complexity.
Inline tests share production limits. Keep one responsibility per function
and module. Extract a named decision or operation when it becomes independent.
Avoid splitting a coherent expression merely to meet a number.

- Use English domain names and meaningful constants. Explain invariants and
  trade-offs in comments. Document public contracts and failure conditions.
- Keep fields private, expose the smallest useful API and prefer typed IDs,
  enums for exclusive states and typed errors. Borrow when ownership stays
  with the caller. Justify expensive copies.
- Forbid unsafe code, production unwrap, debug macros and unfinished stubs.
  Handle ordinary failures with Result. Reserve expect for a documented
  invariant. Never panic on malformed input.
- Keep one source of truth for a rule. Prefer simple concrete code. Introduce
  abstractions only when a consumer or variation needs them.
- Review changes to limits, exceptions and dependencies separately. Require
  explicit approval and a local rationale for any lint exception. Never
  suppress a check or weaken an assertion to pass a build.
