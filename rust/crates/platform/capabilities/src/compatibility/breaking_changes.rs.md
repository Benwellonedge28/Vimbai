<!-- Legacy profile change mark; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy profile change mark at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Do not turn unsupported legacy mapping into default launch registration.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Legacy profile change mark
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant breaking changes evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and legacy profile change mark evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteBreakingChangesEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Do not turn unsupported legacy mapping into default launch registration. Verify no new execution or external publication.
