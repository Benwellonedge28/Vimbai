<!-- Freeze registered scheme membership snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze registered scheme membership snapshot for SnapshotId, MemberKeys and cut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Do not validate history from totals alone

# Integration

~~~text
Scoped SnapshotId, MemberKeys and cut
   ↓
Freeze registered scheme membership snapshot
   ↓
Authorized snapshots view
~~~

# Scalability

Read scoped snapshots by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding snapshots state.

# Serialization

Versioned scope, SnapshotId, MemberKeys and cut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped balances in candidate refuse replacement.
