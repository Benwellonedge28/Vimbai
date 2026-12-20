<!-- Keep scoped restrictions bound to correct donor record; planned design only, no implementation claimed. -->

# Ownership

This file owns keep scoped restrictions bound to correct donor record for RestrictionCut, donor evidence and disclosure grant.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Do not replace source restriction because totals match

# Integration

~~~text
Scoped RestrictionCut, donor evidence and disclosure grant
   ↓
Keep scoped restrictions bound to correct donor record
   ↓
Authorized donor restrictions review
~~~

# Scalability

Index scoped donor restrictions by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous donor restrictions state.

# Serialization

Versioned scope, RestrictionCut, donor evidence and disclosure grant, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Changed donor restriction fails migration.
