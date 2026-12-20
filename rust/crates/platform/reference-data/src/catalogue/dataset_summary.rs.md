<!-- Operator-safe registry summary; planned design only, no implementation claimed. -->

# Ownership

This file owns operator-safe registry summary at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Allowed metadata does not grant export of private contents.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Operator-safe registry summary
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant dataset summary evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and operator-safe registry summary evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteDatasetSummaryEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Allowed metadata does not grant export of private contents. Verify no new execution or external publication.
