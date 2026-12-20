<!-- Read obligation dates at reviewed edition; planned design only, no implementation claimed. -->

# Ownership

This file owns read obligation dates at reviewed edition for EffectiveInterval, approval scope and policy revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Missing date cannot qualify findings

# Integration

~~~text
Scoped EffectiveInterval, approval scope and policy revision
   ↓
Read obligation dates at reviewed edition
   ↓
Authorized obligation effective period review
~~~

# Scalability

Page indexed obligation effective period records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior obligation effective period status and immutable history.

# Serialization

Versioned scope, EffectiveInterval, approval scope and policy revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Two same controls may need different applicability cut.
