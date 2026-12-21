<!-- Scope ownership root to exact issuer; planned design only, no implementation claimed. -->

# Ownership

This file owns scope ownership root to exact issuer for IssuerId, ClassId and effective cut.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Foreign class with equal label cannot be mapped implicitly

# Integration

~~~text
Scoped IssuerId, ClassId and effective cut
   ↓
Scope ownership root to exact issuer
   ↓
Authorized ownership scope review
~~~

# Scalability

Index scoped ownership scope by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous ownership scope state.

# Serialization

Versioned scope, IssuerId, ClassId and effective cut, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Equal totals and wrong issuer mapping fail.
