# Ownership

This file owns effective policy activation.

Exact planned location: [pinned master](../../../TAXATION-DESIGN.md) line 613; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): Planned module named on line 613 of the pinned master; no implementation at this path.
Proposed qualified behavior: Atomically select approved source version under scope/time and preserve predecessor; conflicts or missing provenance leave original active.

Reconciliation rule: Activation metadata is an observed lifecycle state from its owner, not authority to activate a rule.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
effective policy activation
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

Historical named case `TFX01` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1294.

File-specific proposed acceptance (NotRun): A proposed edition V2 has no activation receipt; retain V1 current and V2 candidate.

Proposed acceptance IDs TFX01, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/taxation/TAXATION-DESIGN.md**, line 613. No Rust implementation exists at the pinned path.
