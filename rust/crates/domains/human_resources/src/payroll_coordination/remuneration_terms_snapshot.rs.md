# Ownership

This file owns effective approved remunerative terms.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1650; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change employment terms, settle funds or post a journal.

# Invariants

Revision 59 source observation at 2187ba166dcc (blob afe9af5a30a4f8db4cbcd383129e4b8860ff9401): Planned module named on line 1650 of the pinned master; no implementation at this path.
Proposed qualified behavior: Separate native currency, rate unit and exact input revision from simulated tax or benefit amounts.

Reconciliation rule: Terms snapshot records preserve exact native currency, rate unit and effective source revision; similar numerical amounts in distinct currencies cannot become interchangeable.

# Integration

```text
authorized worker, payroll or settlement evidence
   ↓
effective approved remunerative terms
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

Historical case `WFX11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1278; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Two synthetic terms descriptors contain amount 10 and distinct abstract currency codes and source revisions; return distinct typed inputs, do not aggregate or invent conversion, and no pay calculation or posting occurs.

Proposed acceptance IDs WFX01, WFX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md**, line 1650. No Rust implementation exists at the pinned path.
