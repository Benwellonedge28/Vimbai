<!-- Retain exact early-settlement proposal versus actual; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact early-settlement proposal versus actual for CandidateBasis, original payment proof and allocation authority.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No discharge from quote or requested status

# Integration

~~~text
Scoped CandidateBasis, original payment proof and allocation authority
   ↓
Retain exact early-settlement proposal versus actual
   ↓
Authorized early settlement review
~~~

# Scalability

Index scoped early settlement at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior early settlement and history.

# Serialization

Versioned scope, CandidateBasis, original payment proof and allocation authority, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Only independently approved USD200/40 allocated.
