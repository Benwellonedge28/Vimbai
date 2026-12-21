<!-- Separate assignment from posting evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns separate assignment from posting evidence for AllocationReadback, AccountingIntent and Ledger proof.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No confirmation from totals or journal description alone

# Integration

~~~text
Scoped AllocationReadback, AccountingIntent and Ledger proof
   ↓
Separate assignment from posting evidence
   ↓
Authorized reconciliation view
~~~

# Scalability

Use bounded pages and a scoped reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original reconciliation unchanged.

# Serialization

Versioned scope, AllocationReadback, AccountingIntent and Ledger proof, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD200/40 coverage survives as application with Ledger outcome unknown.
