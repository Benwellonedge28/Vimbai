# Ownership

This file owns policy version write fence.

Exact planned location: [pinned master](../../TAXATION-DESIGN.md) line 2800; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): Planned module named on line 2800 of the pinned master; no implementation at this path.
Proposed qualified behavior: Freeze effective approved rate with digest; changed policy after review fails unless explicit historically approved applicability stays valid.

Reconciliation rule: Recorded calculation results retain their supplied rate revision and cut, and a later revision does not rewrite earlier records.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
policy version write fence
   ↓
qualified determination, filing or Accounting consumers
```

# Scalability

No semantic limit is imposed on tax profiles, eligible periods or historical editions. Use explicit budgets, continuation and no silent truncation.

# Determinism

Pin version, unit, policy, effective dates and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused and stale authority.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

# Testing

Historical named case `TFX01` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1294.

File-specific proposed acceptance (NotRun): Record R1 refers rate V2 and R2 V3; both remain visible distinctly.

Proposed acceptance IDs TFX01, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/taxation/TAXATION-DESIGN.md**, line 2800. No Rust implementation exists at the pinned path.
