<!-- Prior release relationship; planned design only, no implementation claimed. -->

# Ownership

This file owns prior release relationship at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Corrected mapping preserves both editions and flags owner mismatch.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Prior release relationship
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant release lineage evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and prior release relationship evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteReleaseLineageEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Corrected mapping preserves both editions and flags owner mismatch. Verify no new execution or external publication.
