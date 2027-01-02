<!-- Legacy Book identity; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy book identity at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Preserve native Book ID despite uncertain profile mapping.

# Integration

~~~text
Versioned books owner evidence
   ↓
Legacy Book identity
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant legacy book evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and legacy book identity evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteLegacyBookEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Preserve native Book ID despite uncertain profile mapping. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `legacy_book.rs`. Tested by `the_native_id_is_kept_while_the_profile_is_unresolved`.
