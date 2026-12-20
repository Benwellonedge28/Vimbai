<!-- New linked timesheet revision; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve admitted correction lineage and original pointer.

# Does not own

This file does not own overwriting old time or posting.

# Invariants

Current correction with owner proof may append once; queued older authority can't update.

# Integration

~~~text
Prior timesheet and exact approved revision receipt
   ↓
New linked timesheet revision
   ↓
History project view
~~~

# Scalability

Read immutable versions by scope.

# Determinism

Expected revision fence before admission.

# Resource safety

No new writer after authority revocation.

# Errors

RevisionConflict, RevokedAuthority.

# Serialization

Record predecessor/successor proof ids.

# Testing

**Proposed; NotRun.** Reopen after commit response loss and verify antecedent unchanged.
