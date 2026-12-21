# Ownership

This file owns unpaid interval evidence.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1153; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change employment terms, settle funds or post a journal.

# Invariants

Revision 59 source observation at 2187ba166dcc (blob afe9af5a30a4f8db4cbcd383129e4b8860ff9401): Planned module named on line 1153 of the pinned master; no implementation at this path.
Proposed qualified behavior: Subtract only admitted nonoverlapping intervals, attach reason, preserve original observations and unsafe conversion refusal.

Reconciliation rule: Observed break intervals retain source identity and only an independently qualified nonoverlapping interval can appear in derived duration metadata; duplicate observations cannot be counted twice.

# Integration

```text
authorized worker, payroll or settlement evidence
   ↓
unpaid interval evidence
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

File-specific proposed acceptance (NotRun): Synthetic observed work interval 09:00–12:00 and one break interval 10:00–10:15 appears twice with same source ID; derived duration either unresolved pending duplicate disposition or explicitly counts one admitted break, with both original observations retained.

Proposed acceptance IDs WFX06, WFX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md**, line 1153. No Rust implementation exists at the pinned path.
