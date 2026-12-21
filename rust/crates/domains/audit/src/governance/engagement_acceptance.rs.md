<!-- Require exact approved scope for engagement; planned design only, no implementation claimed. -->

# Ownership

This file owns require exact approved scope for engagement for EngagementId, approval and applicability cut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not accept work in similarly named engagement

# Integration

~~~text
Scoped EngagementId, approval and applicability cut
   ↓
Require exact approved scope for engagement
   ↓
Authorized engagement acceptance review
~~~

# Scalability

Page indexed engagement acceptance records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior engagement acceptance status and immutable history.

# Serialization

Versioned scope, EngagementId, approval and applicability cut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** E2 evidence rejected for E1.
