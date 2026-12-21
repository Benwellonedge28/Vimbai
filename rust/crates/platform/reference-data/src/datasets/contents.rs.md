<!-- Dataset content visibility; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset content visibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Privileged metadata reader cannot export restricted content.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Dataset content visibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant contents evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and dataset content visibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteContentsEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Privileged metadata reader cannot export restricted content. Verify no new execution or external publication.
