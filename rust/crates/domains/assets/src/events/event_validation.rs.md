<!-- Validate scoped event idempotency; planned design only, no implementation claimed. -->

# Ownership

This file owns validate scoped event idempotency for AssetEventId, source scope and semantic digest.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Replayed same operation no duplicate; altered lineage blocked

# Integration

~~~text
Scoped AssetEventId, source scope and semantic digest
   ↓
Validate scoped event idempotency
   ↓
Authorized event validation view
~~~

# Scalability

Use bounded pages and a scoped event validation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original event validation unchanged.

# Serialization

Versioned scope, AssetEventId, source scope and semantic digest, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Lost acknowledgement resolves original owner outcome.
