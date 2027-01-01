# Architecture review

Dependencies flow from CLI and future adapters through socion-host to socion.
The engine owns the only mutable timeline. Host inputs carry elapsed samples
or explicit commands. Expose read-only views. Keep wall clocks, I/O, storage,
networking, sleeping and ambient randomness outside transitions.

A response to a withdrawn request must check its ID again before recording
acceptance. Preserve equal-time order, inclusive deadlines and state on
rejection. Verify with both demo traces and the stale-response tests.
Serial commits simplify replay and can delay new commands under load.
Measure that delay before adding workers. Workers may only propose changes.

Use modules for distinct responsibilities. Add crates for real dependency
boundaries. Reject cycles and infrastructure types in public domain APIs.
Inspect `cargo tree --workspace --locked` on dependency changes. Document
cost, failure modes, licensing and recovery before accepting an external
dependency. See [decisions](DECISIONS.md) for the persistence boundary.
