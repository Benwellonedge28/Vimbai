<!-- Keep fiduciary title and reporting grants separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep fiduciary title and reporting grants separate for ActorRoleRef and report audience scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Fiduciary role alone cannot disclose

# Integration

~~~text
Scoped ActorRoleRef and report audience scope
   ↓
Keep fiduciary title and reporting grants separate
   ↓
Authorized fiduciaries review
~~~

# Scalability

Page indexed fiduciaries records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior fiduciaries status and immutable history.

# Serialization

Versioned scope, ActorRoleRef and report audience scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked recipient sees nothing.
