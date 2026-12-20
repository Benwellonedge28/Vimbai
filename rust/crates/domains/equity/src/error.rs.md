<!-- Keep provisional interest failure scoped; planned design only, no implementation claimed. -->

# Ownership

This file owns keep provisional interest failure scoped for IssuerScope, DraftRef and validation outcome.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

No error detail reveals foreign register rows

# Integration

~~~text
Scoped IssuerScope, DraftRef and validation outcome
   ↓
Keep provisional interest failure scoped
   ↓
Authorized error review
~~~

# Scalability

Index scoped error by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous error state.

# Serialization

Versioned scope, IssuerScope, DraftRef and validation outcome, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Draft change denied with unchanged outstanding count.
