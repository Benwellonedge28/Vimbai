<!-- Authoritative alias ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns authoritative alias ownership at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Equal counts cannot substitute for same scoped alias owner.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Authoritative alias ownership
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant ownership evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and authoritative alias ownership evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteOwnershipEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Equal counts cannot substitute for same scoped alias owner. Verify no new execution or external publication.
