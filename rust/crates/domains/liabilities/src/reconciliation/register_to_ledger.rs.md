<!-- Match original durable posting operation exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns match original durable posting operation exactly for RegisterFactRef, LedgerOpId and scope.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Preserve unresolved state if owner lookup lacks evidence

# Integration

~~~text
Scoped RegisterFactRef, LedgerOpId and scope
   ↓
Match original durable posting operation exactly
   ↓
Authorized register to ledger view
~~~

# Scalability

Use bounded pages and a scoped register to ledger index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original register to ledger unchanged.

# Serialization

Versioned scope, RegisterFactRef, LedgerOpId and scope, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Lost response resolves original receipt or remains unknown.
