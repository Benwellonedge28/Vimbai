<!-- Version quantity conversions; planned design only, no implementation claimed. -->

# Ownership

This file owns version quantity conversions for PackageUnit, lot, factor and edition.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Conversion factor is fixed at recorded intake; missing lot remains unresolved

# Integration

~~~text
Scoped PackageUnit, lot, factor and edition
   ↓
Version quantity conversions
   ↓
Authorized quantity binding view
~~~

# Scalability

Index by scoped quantity binding key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for quantity binding.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PackageUnit, lot, factor and edition, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Three R1 cartons preserve 36 after R2 changes the factor.
