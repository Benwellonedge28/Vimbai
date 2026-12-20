<!-- Bind work to approved engagement scope; planned design only, no implementation claimed. -->

# Ownership

This file owns bind work to approved engagement scope for EngagementCut and ScopeEdition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Work from alternate scope cannot join by label

# Integration

~~~text
Scoped EngagementCut and ScopeEdition
   ↓
Bind work to approved engagement scope
   ↓
Authorized audit context review
~~~

# Scalability

Page indexed audit context records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior audit context status and immutable history.

# Serialization

Versioned scope, EngagementCut and ScopeEdition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** E2 work refused in E1.
