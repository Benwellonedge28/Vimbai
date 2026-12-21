<!-- Read exact effective period for coverage review; planned design only, no implementation claimed. -->

# Ownership

This file owns read exact effective period for coverage review for PolicyId, scope and effective intervals.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Quote dates alone do not make an effective bound policy

# Integration

~~~text
Scoped PolicyId, scope and effective intervals
   ↓
Read exact effective period for coverage review
   ↓
Authorized policy period view
~~~

# Scalability

Read scoped policy period by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding policy period state.

# Serialization

Versioned scope, PolicyId, scope and effective intervals, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Future proposed date leaves prior policy state unchanged.
