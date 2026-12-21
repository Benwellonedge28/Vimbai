<!-- Link correction to exact previous schedule rows; planned design only, no implementation claimed. -->

# Ownership

This file owns link correction to exact previous schedule rows for CorrectionOpId and original schedule row identities.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Lost response cannot create second correction

# Integration

~~~text
Scoped CorrectionOpId and original schedule row identities
   ↓
Link correction to exact previous schedule rows
   ↓
Authorized corrections review
~~~

# Scalability

Index scoped corrections at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior corrections and history.

# Serialization

Versioned scope, CorrectionOpId and original schedule row identities, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Retry original operation returns one corrected edition.
