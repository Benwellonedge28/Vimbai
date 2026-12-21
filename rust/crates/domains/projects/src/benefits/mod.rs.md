# Ownership

This file owns the proposed `benefits/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/benefits/mod.rs`.

Exact owner placement: `src/benefits/mod.rs`, pinned master line 2345.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Project completion cannot qualify an expected gain as realized.

# Invariants

Expose benefit planning and review separately from the collection and authority of external measurements. Project completion cannot qualify an expected gain as realized.

Separate planned benefit, observed metric and qualified achievement.

# Integration

```text
qualified measurement owner
   ↓
benefits/mod.rs
   ↓
Projects benefit review
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least IncomparableMeasurement / EvidenceMissing. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `benefit_id, baseline_revision, observed_cut, unit, coverage` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific proposed acceptance (NotRun): A USD100 benefit forecast and USD100 observation with wrong project evidence cannot qualify achievement; forecast unchanged.

Original acceptance context: See [R02](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r02). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
