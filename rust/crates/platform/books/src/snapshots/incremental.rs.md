<!-- Incremental history view; planned design only, no implementation claimed. -->

# Ownership

This file owns incremental history view at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Later missing changes remain unknown without issuing sync.

# Integration

~~~text
Versioned books owner evidence
   ↓
Incremental history view
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant incremental evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and incremental history view evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteIncrementalEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Later missing changes remain unknown without issuing sync. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `incremental.rs`. Tested by `what_came_after_is_marked_unknown`.
