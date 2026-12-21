<!-- Keep unassigned pool remainder explicit; planned design only, no implementation claimed. -->

# Ownership

This file owns keep unassigned pool remainder explicit for PoolQty and qualified assignment entries.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

No even division of residual without authority

# Integration

~~~text
Scoped PoolQty and qualified assignment entries
   ↓
Keep unassigned pool remainder explicit
   ↓
Authorized residual interest review
~~~

# Scalability

Index scoped residual interest by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous residual interest state.

# Serialization

Versioned scope, PoolQty and qualified assignment entries, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** 60 minus 25 minus 20 leaves 15 unassigned.
