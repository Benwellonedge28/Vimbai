<!-- Legacy membership evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy membership evidence at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Equal Book counts with crossed membership owners block migration.

# Integration

~~~text
Versioned books owner evidence
   ↓
Legacy membership evidence
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant legacy membership evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and legacy membership evidence evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteLegacyMembershipEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Equal Book counts with crossed membership owners block migration. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `legacy_membership.rs`. Tested by `equal_counts_with_owners_crossed_are_caught`.
