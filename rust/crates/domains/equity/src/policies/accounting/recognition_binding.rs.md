<!-- Separate proposed facts and financial outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns separate proposed facts and financial outcome for EquityEventRef and owner recognition reference.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Do not claim posting from classification or approval

# Integration

~~~text
Scoped EquityEventRef and owner recognition reference
   ↓
Separate proposed facts and financial outcome
   ↓
Authorized recognition binding review
~~~

# Scalability

Index scoped recognition binding by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous recognition binding state.

# Serialization

Versioned scope, EquityEventRef and owner recognition reference, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Approved declaration has unresolved Ledger status.
