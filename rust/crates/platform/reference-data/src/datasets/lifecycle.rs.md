<!-- Edition lifecycle observation; planned design only, no implementation claimed. -->

# Ownership

This file owns edition lifecycle observation at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Missing final fragment stays staged rather than active.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Edition lifecycle observation
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant lifecycle evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and edition lifecycle observation evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteLifecycleEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Missing final fragment stays staged rather than active. Verify no new execution or external publication.
