<!-- Sync-route compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns sync-route compatibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Old offline rows restored without interpreting historical plan as sync authorization.

# Integration

~~~text
Versioned books owner evidence
   ↓
Sync-route compatibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant compatibility evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and sync-route compatibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCompatibilityEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Old offline rows restored without interpreting historical plan as sync authorization. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `an_old_row_does_not_authorise_sync`.
