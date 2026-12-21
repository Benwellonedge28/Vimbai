<!-- Distinguish due confirmed and allocated contribution; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish due confirmed and allocated contribution for DueRef, confirmed evidence and allocated status.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Unallocated receipt is visible and not silently consumed

# Integration

~~~text
Scoped DueRef, confirmed evidence and allocated status
   ↓
Distinguish due confirmed and allocated contribution
   ↓
Authorized contribution status view
~~~

# Scalability

Read scoped contribution status by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding contribution status state.

# Serialization

Versioned scope, DueRef, confirmed evidence and allocated status, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD80 fund receipt applies only once to correct member.
