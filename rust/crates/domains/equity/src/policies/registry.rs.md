<!-- Preserve scoped policy registry identity; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve scoped policy registry identity for IssuerId, PolicyId and edition.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Do not infer current policy from same display name

# Integration

~~~text
Scoped IssuerId, PolicyId and edition
   ↓
Preserve scoped policy registry identity
   ↓
Authorized registry review
~~~

# Scalability

Index scoped registry by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous registry state.

# Serialization

Versioned scope, IssuerId, PolicyId and edition, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Wrong mapped issuer policy blocks cutover.
