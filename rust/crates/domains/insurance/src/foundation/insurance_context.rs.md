<!-- Scope intake context; planned design only, no implementation claimed. -->

# Ownership

This file owns scope intake context for BookId and ActorContext.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not resolve applicant before exact Book grant

# Integration

~~~text
Scoped BookId and ActorContext
   ↓
Scope intake context
   ↓
Authorized insurance context review
~~~

# Scalability

Page indexed insurance context records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior insurance context status and immutable history.

# Serialization

Versioned scope, BookId and ActorContext, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Foreign Book application denied without revealing party.
