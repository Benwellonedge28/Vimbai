# Ownership

This file owns nonduplicating half-open working intervals.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1147; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change employment terms, settle funds or post a journal.

# Invariants

Revision 59 source observation at 2187ba166dcc (blob afe9af5a30a4f8db4cbcd383129e4b8860ff9401): Planned module named on line 1147 of the pinned master; no implementation at this path.
Proposed qualified behavior: Store timezone, UTC instants and local offset, split at boundaries deterministically and reject overlapping intervals without authorized resolution.

Reconciliation rule: An interval record retains start and end UTC instants, local offsets and exact calendar edition; repeated display-local time cannot merge distinct actual observations.

# Integration

```text
authorized worker, payroll or settlement evidence
   ↓
nonduplicating half-open working intervals
   ↓
qualified workforce, payroll or Accounting consumers
```

# Scalability

No semantic limit is imposed on workers, eligible periods or history. Use explicit budgets, continuation and no silent truncation.

# Determinism

Pin version, unit, policy, effective dates and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused and stale authority.

# Serialization

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

# Testing

Historical case `WFX06` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1273; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Two synthetic observations both display 01:30 but carry offsets +01:00 and +00:00 and distinct UTC instants; return distinct identities and recorded ordering, preserve original offsets, and reject a third interval missing calendar edition as unresolved.

Proposed acceptance IDs WFX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md**, line 1147. No Rust implementation exists at the pinned path.
