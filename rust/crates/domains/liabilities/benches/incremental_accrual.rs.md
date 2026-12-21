# Ownership

This file owns the incremental accrual contract in Liabilities `benches`. Planned Rust target: `benches/incremental_accrual.rs`; repository [design](../LIABILITIES-DESIGN.md) at pinned line 926. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Benchmark resumable calendar handling and prove no duplicate accepted accrual under replay. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

```text
Seeded Liability fixtures
   ↓
incremental accrual
   ↓
Performance and correctness evidence
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid benches records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned source and stable mapping ID, then recorded fixture seed. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage all migrations and test data away from live data; validate matched receipts before separate controlled activation.

# Errors

Use typed outcomes for FixtureInvalid / ActivationBlocked / AmbiguousMapping / NotRun. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `fixture_ref`, `pin`, `dataset_scale`, `metric`, `resource_budget`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D137-H](../LIABILITIES-ACCEPTANCE-137.md#d137-h) (NotRun). Change one stable link while retaining row counts and totals; detect mismatch before migration or readiness certification. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L926) declares this planned module, not an active implementation. Extend [D137-H](../LIABILITIES-ACCEPTANCE-137.md#d137-h) using isolated synthetic fixtures only.

Compare incremental accrual against full recomputation per scoped obligation and exact typed amount. Replay produces no duplicate and latency is not a business correctness oracle.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
