<!-- Consistent historical snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns consistent historical snapshot at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Required component coverage cannot be inferred from metadata equality.

# Integration

~~~text
Versioned books owner evidence
   ↓
Consistent historical snapshot
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant consistency evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and consistent historical snapshot evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteConsistencyEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Required component coverage cannot be inferred from metadata equality. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `consistency.rs`. Tested by `matching_metadata_with_a_missing_part_is_not_consistent`.
