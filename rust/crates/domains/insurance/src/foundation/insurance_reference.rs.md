<!-- Keep stable policy refs distinct from labels; planned design only, no implementation claimed. -->

# Ownership

This file owns keep stable policy refs distinct from labels for IssuerId and ScopedPolicyRef.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Same reference display not authority

# Integration

~~~text
Scoped IssuerId and ScopedPolicyRef
   ↓
Keep stable policy refs distinct from labels
   ↓
Authorized insurance reference review
~~~

# Scalability

Page indexed insurance reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior insurance reference status and immutable history.

# Serialization

Versioned scope, IssuerId and ScopedPolicyRef, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Duplicate visible number across Books remains isolated.
