<!-- Legacy sync observation; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy sync observation at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Restored historical sync status cannot enqueue new writes.

# Integration

~~~text
Versioned books owner evidence
   ↓
Legacy sync observation
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant legacy sync evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and legacy sync observation evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteLegacySyncEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Restored historical sync status cannot enqueue new writes. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `legacy_sync.rs`. Tested by `a_restored_position_queues_nothing_until_the_device_checks_in`.
