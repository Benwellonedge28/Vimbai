<!-- Authenticate report reader within scheme scope; planned design only, no implementation claimed. -->

# Ownership

This file owns authenticate report reader within scheme scope for SchemeScope and current GrantRevision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Old authorization not valid for current release

# Integration

~~~text
Scoped SchemeScope and current GrantRevision
   ↓
Authenticate report reader within scheme scope
   ↓
Authorized scope review
~~~

# Scalability

Page indexed scope records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior scope status and immutable history.

# Serialization

Versioned scope, SchemeScope and current GrantRevision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked recipient sees no title.
