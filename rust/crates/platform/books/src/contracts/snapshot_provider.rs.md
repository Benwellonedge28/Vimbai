<!-- Owner snapshot provider contract; planned design only, no implementation claimed. -->

# Ownership

This file owns owner snapshot provider contract at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Metadata without the entire required archive is incomplete.

# Integration

~~~text
Versioned books owner evidence
   ↓
Owner snapshot provider contract
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant snapshot provider evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and owner snapshot provider contract evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteSnapshotProviderEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Metadata without the entire required archive is incomplete. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `snapshot_provider.rs`. Tested by `metadata_without_the_archive_is_incomplete`.
