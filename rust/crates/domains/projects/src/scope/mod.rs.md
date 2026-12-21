# Ownership

This file owns the proposed `scope/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/scope/mod.rs`.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 850; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. A proposed change cannot modify the current approved scope until applied by its owner.

# Invariants

Expose approved scope, exclusions and change lineage without replacing contractual terms. A proposed change cannot modify the current approved scope until applied by its owner.

Reconciliation rule: Scope display preserves approved scope, proposed exclusions and change references independently until owner confirms application. Explicit child contracts: `acceptance_criteria.rs`, `assumptions.rs`, `constraints.rs`, `excluded_work.rs`, `included_work.rs`, `scope_baseline.rs`, `scope_boundary.rs`, `scope_change_reference.rs`, `scope_deviation.rs`, `scope_statement.rs`, `scope_validation.rs`, `scope_verification.rs`.

# Integration

```text
approved scope and governing change owner
   ↓
scope/mod.rs
   ↓
Projects planning and acceptance
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least ScopeMismatch / StaleRevision. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `scope_id, scope_revision, approval_ref, exclusions` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

File-specific acceptance (NotRun): Given approved scope including item S, draft removal request Q and no applied outcome, display S in approved scope and Q pending.

See [R01](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r01). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
