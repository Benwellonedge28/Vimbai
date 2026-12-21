# Ownership

This file owns at most one filing intent per authorised edition.

Exact planned location: [pinned master](../../TAXATION-DESIGN.md) line 2806; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): Planned module named on line 2806 of the pinned master; no implementation at this path.
Proposed qualified behavior: One local qualification, source policy controls receipt read-back; no duplicate effects after lost acknowledgment.

Reconciliation rule: Historical filing records are keyed by their original submission identity and version, not by a display label.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
at most one filing intent per authorised edition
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

Historical named case `TFX05` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1298.

File-specific proposed acceptance (NotRun): Two records share label Return but distinct filing IDs; retain separate history and no claim of acceptance.

Proposed acceptance IDs TFX05, TFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/taxation/TAXATION-DESIGN.md**, line 2806. No Rust implementation exists at the pinned path.
