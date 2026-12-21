<!-- Preserve settlement measurements independently; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve settlement measurements independently for Exact Money, valuation status and verified receipt refs.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Legacy paid amount not authoritative financial evidence

# Integration

~~~text
Scoped Exact Money, valuation status and verified receipt refs
   ↓
Preserve settlement measurements independently
   ↓
Authorized measurement binding review
~~~

# Scalability

Index scoped measurement binding by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous measurement binding state.

# Serialization

Versioned scope, Exact Money, valuation status and verified receipt refs, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** USD100 paid label and USD60 verified leave USD40 unsettled.
