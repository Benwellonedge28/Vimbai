<!-- Review typed cap differences by edition; planned design only, no implementation claimed. -->

# Ownership

This file owns review typed cap differences by edition for OriginalCap and current bound edition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Missing remains unknown, not zero

# Integration

~~~text
Scoped OriginalCap and current bound edition
   ↓
Review typed cap differences by edition
   ↓
Authorized coverage limit reconciliation review
~~~

# Scalability

Page indexed coverage limit reconciliation records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior coverage limit reconciliation status and immutable history.

# Serialization

Versioned scope, OriginalCap and current bound edition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Previous zero and later absent stay distinguishable.
