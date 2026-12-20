<!-- Dataset identity and readiness; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset identity and readiness at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Retain previous qualified dataset and mark candidate incomplete.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Dataset identity and readiness
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant dataset evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and dataset identity and readiness evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteDatasetEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Retain previous qualified dataset and mark candidate incomplete. Verify no new execution or external publication.
