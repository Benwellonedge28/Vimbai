<!-- Working time / actual working hours; planned design only, no implementation claimed. -->

# Ownership

This file owns validated actual hours.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change employment terms, settle funds or post a journal.

# Invariants

Compute from admissible dated intervals and recorded inclusions, exclude unknown intervals instead of filling zero, require approved source for payroll. References to workers or eligibility are opaque synthetic IDs in fixtures; do not copy private source fields. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
authorized worker, payroll or settlement evidence
   ↓
Working time / actual working hours
   ↓
qualified workforce, payroll or Accounting consumers
~~~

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

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: Compute from admissible dated intervals and recorded inclusions, exclude unknown intervals instead of filling zero, require approved source for payroll. Denied or repeated input cannot create a second owner receipt.
