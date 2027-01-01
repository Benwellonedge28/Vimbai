<!-- Evidence Budget owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `resource_management/evidence_budget` contract for bounded ledger query or scheduled worker. The pinned owner design declares `src/resource_management/evidence_budget.rs` at line 11220.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Restrict retrieved payload fields and volume; required but omitted evidence prevents a qualified grade. Work exhaustion changes coverage and progress, never accounting semantics.

# Integration

~~~text
Runtime budgets and approved request scope
   ↓
Evidence Budget owner evidence
   ↓
bounded ledger query or scheduled worker
~~~

# Scalability

No semantic limit is imposed on eligible scoped resource management work. Use bounded buffers, native concurrency and explicit ownership/cleanup on all stop paths. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded buffers, native concurrency and explicit ownership/cleanup on all stop paths. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for BudgetExhausted, Cancelled, RestartRequired. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with BudgetPolicy, Checkpoint, StopReason, Scope, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: The worker exhausts budget after durably delivering row 50; row 51 was fetched but never acknowledged. Expected: Return partial with typed exhaustion and resume after 50; row 51 is delivered once in the resulting applied set, with no inferred financial effect. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-01

Built in `evidence_budget.rs`. The ledger kernel's own types are reused rather than made again.
