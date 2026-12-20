<!-- Concurrency / cumulative basis reservation; planned design only, no implementation claimed. -->

# Ownership

This file owns once-only year-to-date eligibility consumption.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change employment terms, settle funds or post a journal.

# Invariants

Atomically check and reserve exact employee/year/policy allowance basis; separate written reservations and actual ledger effects. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
authorized worker, payroll or settlement evidence
   ↓
Concurrency / cumulative basis reservation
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

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: Atomically check and reserve exact employee/year/policy allowance basis; separate written reservations and actual ledger effects. Denied or repeated input cannot create a second owner receipt.
