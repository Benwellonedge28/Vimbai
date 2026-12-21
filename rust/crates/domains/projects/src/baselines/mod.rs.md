# Ownership

This file owns the proposed `baselines/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/baselines/mod.rs`.

Exact owner placement: `src/baselines/mod.rs`, pinned master line 1135.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Previously approved editions remain immutable.

# Invariants

Expose immutable baseline editions and controlled active pointer updates without migrating financial budgets. Previously approved editions remain immutable.

Approved baseline stays immutable while proposed or approved successors retain their own effective editions.

# Integration

```text
qualified baseline approval
   ↓
baselines/mod.rs
   ↓
Projects scheduling and variance
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least StaleRevision / ApprovalRequired. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `baseline_id, approved_revision, active_pointer` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific proposed acceptance (NotRun): Change draft finish from June to July. Historical approved June remains queryable and current approved view obeys approved edition.

Original acceptance context: See [R01](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r01). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
