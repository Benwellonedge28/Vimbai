<!-- Record finite useful life basis; planned design only, no implementation claimed. -->

# Ownership

This file owns record finite useful life basis for LifeEvidenceRef, AssetClass and policy edition.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Finite life input does not grant cessation or post entries

# Integration

~~~text
Scoped LifeEvidenceRef, AssetClass and policy edition
   ↓
Record finite useful life basis
   ↓
Authorized finite life view
~~~

# Scalability

Index scoped finite life and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous finite life unchanged.

# Serialization

Versioned scope, LifeEvidenceRef, AssetClass and policy edition, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Valid life and authorized basis compute candidate, not retirement.
