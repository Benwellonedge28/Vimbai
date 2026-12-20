<!-- Require exact obligation source evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns require exact obligation source evidence for ObligationId, contract and owner scope.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Wrong Book proof cannot be admitted even identical amount

# Integration

~~~text
Scoped ObligationId, contract and owner scope
   ↓
Require exact obligation source evidence
   ↓
Authorized obligation evidence view
~~~

# Scalability

Use bounded pages and a scoped obligation evidence index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original obligation evidence unchanged.

# Serialization

Versioned scope, ObligationId, contract and owner scope, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** C2 gives two stable obligations with unchanged replay totals.
