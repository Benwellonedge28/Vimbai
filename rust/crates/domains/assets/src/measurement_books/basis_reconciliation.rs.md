<!-- Compare basis sources per component; planned design only, no implementation claimed. -->

# Ownership

This file owns compare basis sources per component for BasisSet, stable component mapping and time cut.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Basis totals cannot hide reassigned components

# Integration

~~~text
Scoped BasisSet, stable component mapping and time cut
   ↓
Compare basis sources per component
   ↓
Authorized basis reconciliation view
~~~

# Scalability

Use bounded pages and a scoped basis reconciliation index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original basis reconciliation unchanged.

# Serialization

Versioned scope, BasisSet, stable component mapping and time cut, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Swapped equal component values fail validation.
