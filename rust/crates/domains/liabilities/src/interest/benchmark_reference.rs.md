<!-- Link original benchmark evidence independently; planned design only, no implementation claimed. -->

# Ownership

This file owns link original benchmark evidence independently for BenchmarkId, DateCut and scope proof.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Reference is not a current fact or qualified FX conversion

# Integration

~~~text
Scoped BenchmarkId, DateCut and scope proof
   ↓
Link original benchmark evidence independently
   ↓
Authorized benchmark reference review
~~~

# Scalability

Index scoped benchmark reference at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior benchmark reference and history.

# Serialization

Versioned scope, BenchmarkId, DateCut and scope proof, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Unavailable trusted basis cannot combine USD and ZWG.
