<!-- Bind obligation identity to exact approved applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns bind obligation identity to exact approved applicability for ObligationKey and authority scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No cross-edition substitution

# Integration

~~~text
Scoped ObligationKey and authority scope
   ↓
Bind obligation identity to exact approved applicability
   ↓
Authorized obligation id review
~~~

# Scalability

Page indexed obligation id records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior obligation id status and immutable history.

# Serialization

Versioned scope, ObligationKey and authority scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Two same rules can have different applicable scopes.
