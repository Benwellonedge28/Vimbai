<!-- Preserve scoped offer evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve scoped offer evidence only for ProtectiveRightRef, NoticeRef and record-date edition.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Declaring right does not issue units or trigger execution

# Integration

~~~text
Scoped ProtectiveRightRef, NoticeRef and record-date edition
   ↓
Preserve scoped offer evidence only
   ↓
Authorized preemption rights review
~~~

# Scalability

Index scoped preemption rights by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous preemption rights state.

# Serialization

Versioned scope, ProtectiveRightRef, NoticeRef and record-date edition, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Stale record-date stops new exercise while prior qualified evidence remains.
