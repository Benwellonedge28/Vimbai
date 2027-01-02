<!-- Snapshot completeness projection; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot completeness projection at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Compare all archive byte summaries before showing verified.

# Integration

~~~text
Versioned books owner evidence
   ↓
Snapshot completeness projection
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant verification evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and snapshot completeness projection evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteVerificationEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Compare all archive byte summaries before showing verified. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `verification.rs`. Tested by `one_changed_part_fails_verification`.
