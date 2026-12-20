<!-- Qualify explicit day/period handling; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify explicit day/period handling for PolicyEdition, eligible start/end dates and cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Unverified calendar assumptions block candidate

# Integration

~~~text
Scoped PolicyEdition, eligible start/end dates and cut
   ↓
Qualify explicit day/period handling
   ↓
Authorized partial period review
~~~

# Scalability

Index scoped partial period at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior partial period and history.

# Serialization

Versioned scope, PolicyEdition, eligible start/end dates and cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Partial-period valuation does not change asset status.
