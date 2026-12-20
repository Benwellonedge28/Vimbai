<!-- Edition compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns edition compatibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Alias owner mismatch fails despite identical records count.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Edition compatibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant compatibility evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and edition compatibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCompatibilityEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Alias owner mismatch fails despite identical records count. Verify no new execution or external publication.
