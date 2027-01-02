<!-- Scope conflict projection; planned design only, no implementation claimed. -->

# Ownership

This file owns scope conflict projection at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Conflicting owner identities remain unresolved even with same Book count.

# Integration

~~~text
Versioned books owner evidence
   ↓
Scope conflict projection
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant conflict context evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and scope conflict projection evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteConflictContextEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Conflicting owner identities remain unresolved even with same Book count. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `conflict_context.rs`. Tested by `different_owners_stay_unresolved`.
