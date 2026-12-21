<!-- Scoped reference data projection; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped reference data projection at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Show only permitted metadata with no implicit private dataset export.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Scoped reference data projection
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant projection evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and scoped reference data projection evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteProjectionEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Show only permitted metadata with no implicit private dataset export. Verify no new execution or external publication.
