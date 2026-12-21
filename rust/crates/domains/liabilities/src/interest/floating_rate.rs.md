<!-- Qualify referenced index observation narrowly; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify referenced index observation narrowly for InstrumentScope, index revision and observation cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Missing rate cannot silently assume zero or one

# Integration

~~~text
Scoped InstrumentScope, index revision and observation cut
   ↓
Qualify referenced index observation narrowly
   ↓
Authorized floating rate review
~~~

# Scalability

Index scoped floating rate at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior floating rate and history.

# Serialization

Versioned scope, InstrumentScope, index revision and observation cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Unavailable quote leaves accepted original terms readable.
