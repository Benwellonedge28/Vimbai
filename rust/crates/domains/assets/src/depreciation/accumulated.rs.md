<!-- Track exact accumulated calculation basis; planned design only, no implementation claimed. -->

# Ownership

This file owns track exact accumulated calculation basis for ScheduleEdition and prior accumulated candidate.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Never collapse candidate and posted accumulated balances

# Integration

~~~text
Scoped ScheduleEdition and prior accumulated candidate
   ↓
Track exact accumulated calculation basis
   ↓
Authorized accumulated review
~~~

# Scalability

Index scoped accumulated at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior accumulated and history.

# Serialization

Versioned scope, ScheduleEdition and prior accumulated candidate, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD900 schedule aggregate does not prove expense posted.
