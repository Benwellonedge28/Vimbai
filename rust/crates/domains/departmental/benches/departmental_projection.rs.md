# Ownership

This file owns the departmental projection contract in Departmental `benches`. Planned Rust target: `benches/departmental_projection.rs`; repository [design](../DEPARTMENTAL-DESIGN.md) at pinned line 3880. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Measure isolated rebuild and activation through a known watermark with work queued concurrently. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Version-pinned workload fixtures
   ↓
departmental projection
   ↓
Performance measurements and release review
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid benches records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by recorded seed/schedule and fixture ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Isolate fixtures, bound test resources and do not issue actions against real owners; capture exact reproducibility details.

# Errors

Use typed outcomes for FixtureInvalid / NotRun / Blocked / Fail. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `fixture_id`, `config_revision`, `scale`, `phase`, `latency`, `resource_observation`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D136-H](../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-h) (NotRun). Record pin, seed, scenario and qualified observed effect; assert expected prior and final state before measuring. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L3880) declares this planned path. Nothing here asserts implemented behavior. Extend [D136-H](../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-h) using only scoped synthetic fixtures:

Benchmark seeded competing scoped operations and a disjoint operation only after canonical historical projection, stable IDs and rejected-effect nonoccurrence match the reference. Timing is measurement, not a pass oracle.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
