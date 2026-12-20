<!-- Reference express grace terms without changing dates; planned design only, no implementation claimed. -->

# Ownership

This file owns reference express grace terms without changing dates for AgreementVersion, grace windows and scope.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Never infer grace from monthly legacy display

# Integration

~~~text
Scoped AgreementVersion, grace windows and scope
   ↓
Reference express grace terms without changing dates
   ↓
Authorized grace period review
~~~

# Scalability

Index scoped grace period at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior grace period and history.

# Serialization

Versioned scope, AgreementVersion, grace windows and scope, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Original irregular contract dates remain pinned.
