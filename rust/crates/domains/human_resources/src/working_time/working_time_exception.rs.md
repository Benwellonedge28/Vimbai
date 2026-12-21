# Ownership

This file owns anomaly and data quality state.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1159; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change employment terms, settle funds or post a journal.

# Invariants

Revision 59 source observation at 2187ba166dcc (blob afe9af5a30a4f8db4cbcd383129e4b8860ff9401): Planned module named on line 1159 of the pinned master; no implementation at this path.
Proposed qualified behavior: Retain duplicated or incomplete observations as exception dispositions, avoid automatic conversion to zero-pay or approved hours.

Reconciliation rule: Observation exceptions retain distinct duplicate, incomplete and unresolved states; lack of approved duration evidence is not observed zero time.

# Integration

```text
authorized worker, payroll or settlement evidence
   ↓
anomaly and data quality state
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

Historical case `WFX15` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1282; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Supply one synthetic observation with explicit zero duration and another with missing end instant; return first as observed zero and second as incomplete, retaining original references and no payroll or approval effect.

Proposed acceptance IDs WFX01, WFX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md**, line 1159. No Rust implementation exists at the pinned path.
