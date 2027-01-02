<!-- Snapshot read fence; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot read fence at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Restoring a snapshot does not revive revoked write authority.

# Integration

~~~text
Versioned books owner evidence
   ↓
Snapshot read fence
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant snapshot guard evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and snapshot read fence evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteSnapshotGuardEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Restoring a snapshot does not revive revoked write authority. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `snapshot_guard.rs`. Tested by `a_revoked_writer_stays_revoked`.
