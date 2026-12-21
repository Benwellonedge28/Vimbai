<!-- Conserve exact amount across schedule slices; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve exact amount across schedule slices for BasisRevision, approved rounding mode and classified residues.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No silently mixing currencies or smoothing term amount

# Integration

~~~text
Scoped BasisRevision, approved rounding mode and classified residues
   ↓
Conserve exact amount across schedule slices
   ↓
Authorized rounding reconciliation view
~~~

# Scalability

Page scoped rounding reconciliation with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior rounding reconciliation and scoped history.

# Serialization

Versioned scope, BasisRevision, approved rounding mode and classified residues, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Exact USD slices preserve USD1000 and separate ZWG exposure.
