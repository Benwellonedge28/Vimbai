<!-- Execution mode display; planned design only, no implementation claimed. -->

# Ownership

This file owns execution mode display at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Unavailable provider cannot give active mode from descriptor metadata.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Execution mode display
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant execution mode evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and execution mode display evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteExecutionModeEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Unavailable provider cannot give active mode from descriptor metadata. Verify no new execution or external publication.
