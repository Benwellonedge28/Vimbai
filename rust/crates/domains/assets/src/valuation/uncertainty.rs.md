<!-- Retain candidate uncertainty explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns retain candidate uncertainty explicitly for EstimateId, uncertainty status and cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Unknown estimate cannot become recognized cash

# Integration

~~~text
Scoped EstimateId, uncertainty status and cut
   ↓
Retain candidate uncertainty explicitly
   ↓
Authorized uncertainty review
~~~

# Scalability

Index scoped uncertainty at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior uncertainty and history.

# Serialization

Versioned scope, EstimateId, uncertainty status and cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Missing independent receipt leaves no settled proceeds.
