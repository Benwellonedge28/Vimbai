<!-- Require exact Book membership for evidence lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns require exact book membership for evidence lookup for BookRef and current AudienceGrant.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No existence leak after revoke

# Integration

~~~text
Scoped BookRef and current AudienceGrant
   ↓
Require exact Book membership for evidence lookup
   ↓
Authorized book context review
~~~

# Scalability

Page indexed book context records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior book context status and immutable history.

# Serialization

Versioned scope, BookRef and current AudienceGrant, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked reader sees neither names nor counts.
