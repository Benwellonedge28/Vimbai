<!-- Resolve approved stable method version; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve approved stable method version for MethodId and signed-off revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not pick latest after sampling

# Integration

~~~text
Scoped MethodId and signed-off revision
   ↓
Resolve approved stable method version
   ↓
Authorized methodology registry review
~~~

# Scalability

Page indexed methodology registry records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior methodology registry status and immutable history.

# Serialization

Versioned scope, MethodId and signed-off revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same seed and pinned method reproduce sample.
