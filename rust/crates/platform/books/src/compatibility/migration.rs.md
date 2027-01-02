<!-- Migration compatibility status; planned design only, no implementation claimed. -->

# Ownership

This file owns migration compatibility status at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Display unresolved mapped history without deleting old Books.

# Integration

~~~text
Versioned books owner evidence
   ↓
Migration compatibility status
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant migration evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and migration compatibility status evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteMigrationEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Display unresolved mapped history without deleting old Books. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `migration.rs`. Tested by `an_unresolved_book_is_listed_whole_and_never_removed`.
