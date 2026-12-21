# Ownership

This file owns reference calendars and effective timing.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1148; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change employment terms, settle funds or post a journal.

# Invariants

Revision 59 source observation at 2187ba166dcc (blob afe9af5a30a4f8db4cbcd383129e4b8860ff9401): Planned module named on line 1148 of the pinned master; no implementation at this path.
Proposed qualified behavior: Bind authoritative versioned Common calendar and workweek; temporal policy changes create a successor, not historical drift.

Reconciliation rule: Working-time calendar reference binds exact source calendar edition and effective date; an unrelated successor calendar cannot reinterpret historical work records.

# Integration

```text
authorized worker, payroll or settlement evidence
   ↓
reference calendars and effective timing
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

Historical case `WFX08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1275; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Synthetic calendar editions C1 and C2 have different weekly boundaries; a work record explicitly referring C1 retains its original calendar after C2 is added, and a missing edition remains unknown rather than defaulting to C2.

Proposed acceptance IDs WFX06, WFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md**, line 1148. No Rust implementation exists at the pinned path.
