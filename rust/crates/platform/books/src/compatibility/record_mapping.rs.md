<!-- Canonical record mappings; planned design only, no implementation claimed. -->

# Ownership

This file owns canonical record mappings at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Exact scope and owner IDs must match rather than merely row counts.

# Integration

~~~text
Versioned books owner evidence
   ↓
Canonical record mappings
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant record mapping evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and canonical record mappings evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteRecordMappingEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Exact scope and owner IDs must match rather than merely row counts. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `record_mapping.rs`. Tested by `the_same_id_under_another_owner_is_not_the_same_record`.
