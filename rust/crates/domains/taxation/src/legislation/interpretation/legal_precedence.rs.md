# Ownership

This file owns deterministic legislative applicability ranking.

Exact planned location: [pinned master](../../../TAXATION-DESIGN.md) line 601; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): Planned module named on line 601 of the pinned master; no implementation at this path.
Proposed qualified behavior: Evaluate signed priority and interpretation rules at exact cut; ties unresolved rather than arbitrarily picking first or latest.

Reconciliation rule: Supplied precedence decisions are historical evidence with exact rule and edition references, not newly derived legal determinations.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
deterministic legislative applicability ranking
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

File-specific proposed acceptance (NotRun): Two supplied conflicting decisions refer to different editions; show discrepancy without selecting a winner.

Proposed acceptance IDs TFX01, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/taxation/TAXATION-DESIGN.md**, line 601. No Rust implementation exists at the pinned path.
