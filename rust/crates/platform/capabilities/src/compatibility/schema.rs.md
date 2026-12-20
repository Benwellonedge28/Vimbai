<!-- Schema cut compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns schema cut compatibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Stale pre-change capability snapshot cannot qualify new schema.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Schema cut compatibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant schema evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and schema cut compatibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteSchemaEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Stale pre-change capability snapshot cannot qualify new schema. Verify no new execution or external publication.
