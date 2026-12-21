<!-- Keep amortization endpoint distinct from operational termination; planned design only, no implementation claimed. -->

# Ownership

This file owns keep amortization endpoint distinct from operational termination for ScheduleEndRef and independently qualified event.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Residual milestone cannot terminate rights

# Integration

~~~text
Scoped ScheduleEndRef and independently qualified event
   ↓
Keep amortization endpoint distinct from operational termination
   ↓
Authorized cessation review
~~~

# Scalability

Index scoped cessation at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior cessation and history.

# Serialization

Versioned scope, ScheduleEndRef and independently qualified event, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Rights remain without separate cessation proof.
