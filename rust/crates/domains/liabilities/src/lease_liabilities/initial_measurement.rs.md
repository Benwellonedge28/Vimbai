<!-- Preserve original recognized lease basis and references; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original recognized lease basis and references for OriginalBasis, policy and durable evidence cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Subsequent candidate may not overwrite baseline

# Integration

~~~text
Scoped OriginalBasis, policy and durable evidence cut
   ↓
Preserve original recognized lease basis and references
   ↓
Authorized initial measurement review
~~~

# Scalability

Index scoped initial measurement at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior initial measurement and history.

# Serialization

Versioned scope, OriginalBasis, policy and durable evidence cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD1000 retained while USD700 considered separately.
