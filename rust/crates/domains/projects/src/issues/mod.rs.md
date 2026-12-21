# Ownership

This file owns the proposed `issues/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/issues/mod.rs`.

Exact owner placement: `src/issues/mod.rs`, pinned master line 1701.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Keep observed, actioned and verified resolution states separate.

# Invariants

Expose issue reporting and resolution lifecycle, not authoritative safety or regulatory decisions. Keep observed, actioned and verified resolution states separate.

Separate issue observations, reviewed classification and qualified closure.

# Integration

```text
scoped observations and resolution owners
   ↓
issues/mod.rs
   ↓
Projects issue register
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least ResolutionUnverified / RevisionConflict. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `issue_id, source_cut, revision, resolution_evidence` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific proposed acceptance (NotRun): Mock owner acknowledges a new issue and flags triage pending. Display open and not resolved; acknowledging twice leaves one issue.

Original acceptance context: See [R05](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r05). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
