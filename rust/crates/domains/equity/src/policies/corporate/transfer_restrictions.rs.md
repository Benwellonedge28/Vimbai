<!-- Retain restriction links by original position; planned design only, no implementation claimed. -->

# Ownership

This file owns retain restriction links by original position for PositionId, restriction receipt and historical cut.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

No transfer action; wrong migration mapping rejected

# Integration

~~~text
Scoped PositionId, restriction receipt and historical cut
   ↓
Retain restriction links by original position
   ↓
Authorized transfer restrictions review
~~~

# Scalability

Index scoped transfer restrictions by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous transfer restrictions state.

# Serialization

Versioned scope, PositionId, restriction receipt and historical cut, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Same aggregate without original holder restrictions fails.
