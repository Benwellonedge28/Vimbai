<!-- Record independent provider presence and current grant; planned design only, no implementation claimed. -->

# Ownership

This file owns record independent provider presence and current grant for AuthorityRef and viewer authorization cut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Revoked grant disallows metadata and payload

# Integration

~~~text
Scoped AuthorityRef and viewer authorization cut
   ↓
Record independent provider presence and current grant
   ↓
Authorized authority context review
~~~

# Scalability

Page indexed authority context records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior authority context status and immutable history.

# Serialization

Versioned scope, AuthorityRef and viewer authorization cut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** No available provider visibly blocked.
