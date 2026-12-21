<!-- Keep company approved limit scoped; planned design only, no implementation claimed. -->

# Ownership

This file owns keep company approved limit scoped for IssuerScope and policy approval.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No sharing approval across group entities

# Integration

~~~text
Scoped IssuerScope and policy approval
   ↓
Keep company approved limit scoped
   ↓
Authorized company review
~~~

# Scalability

Page indexed company records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior company status and immutable history.

# Serialization

Versioned scope, IssuerScope and policy approval, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Two Books keep independent limit values.
