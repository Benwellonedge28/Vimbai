<!-- Version candidate amortization schedule; planned design only, no implementation claimed. -->

# Ownership

This file owns version candidate amortization schedule for ScheduleVersion, basis and eligible periods.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No replacement of earlier unapproved outcome

# Integration

~~~text
Scoped ScheduleVersion, basis and eligible periods
   ↓
Version candidate amortization schedule
   ↓
Authorized generation review
~~~

# Scalability

Index scoped generation at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior generation and history.

# Serialization

Versioned scope, ScheduleVersion, basis and eligible periods, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** New schedule read does not change posted expense.
