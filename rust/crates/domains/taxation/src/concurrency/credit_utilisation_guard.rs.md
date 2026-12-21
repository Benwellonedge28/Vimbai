# Ownership

This file owns cap and credit-scope reservation.

Exact planned location: [pinned master](../../TAXATION-DESIGN.md) line 2803; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): Planned module named on line 2803 of the pinned master; no implementation at this path.
Proposed qualified behavior: Reserve eligible exact credit under atomic expected version, replay one receipt, and never allow concurrent deductions to exceed approved capacity.

Reconciliation rule: An observed credit-use descriptor retains distinct candidate and independently applied quantities for a common credit identity.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
cap and credit-scope reservation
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

Historical named case `TFX13` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1306.

File-specific proposed acceptance (NotRun): Credit C1 has a proposed utilisation 20 and no applied observation; report pending, prior balance unchanged.

Proposed acceptance IDs TFX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/taxation/TAXATION-DESIGN.md**, line 2803. No Rust implementation exists at the pinned path.
