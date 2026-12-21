<!-- Preserve original return cost basis; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original return cost basis for OriginalLayerRef, quantity and currency.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Return valuation depends on qualified historical layer, not current price

# Integration

~~~text
Scoped OriginalLayerRef, quantity and currency
   ↓
Preserve original return cost basis
   ↓
Authorized valuation contract view
~~~

# Scalability

Index by scoped valuation contract key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for valuation contract.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, OriginalLayerRef, quantity and currency, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two units at original USD3 restore USD6 basis.
