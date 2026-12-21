<!-- Gate appetite artifact sharing by current reader; planned design only, no implementation claimed. -->

# Ownership

This file owns gate appetite artifact sharing by current reader for StatementRev and scoped recipient grant.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Historical approval cannot replace current check

# Integration

~~~text
Scoped StatementRev and scoped recipient grant
   ↓
Gate appetite artifact sharing by current reader
   ↓
Authorized appetite statement review
~~~

# Scalability

Page indexed appetite statement records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior appetite statement status and immutable history.

# Serialization

Versioned scope, StatementRev and scoped recipient grant, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked viewer sees no title or payload.
