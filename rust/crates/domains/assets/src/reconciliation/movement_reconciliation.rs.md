<!-- Verify expected asset movement lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns verify expected asset movement lineage for OperationId, previous position and durable owner result.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Only scoped exact occurrence can resolve uncertain reply

# Integration

~~~text
Scoped OperationId, previous position and durable owner result
   ↓
Verify expected asset movement lineage
   ↓
Authorized movement reconciliation view
~~~

# Scalability

Use bounded pages and a scoped movement reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original movement reconciliation unchanged.

# Serialization

Versioned scope, OperationId, previous position and durable owner result, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Same operation id does not cause second movement.
