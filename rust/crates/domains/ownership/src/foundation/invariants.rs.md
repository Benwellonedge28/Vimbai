<!-- Conserve scoped source identity through migration; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve scoped source identity through migration for IssuerClassKey, holder map and exact units.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Matching totals alone insufficient for qualification

# Integration

~~~text
Scoped IssuerClassKey, holder map and exact units
   ↓
Conserve scoped source identity through migration
   ↓
Authorized invariants review
~~~

# Scalability

Index scoped invariants by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous invariants state.

# Serialization

Versioned scope, IssuerClassKey, holder map and exact units, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Wrong issuer class mapping blocks activation.
