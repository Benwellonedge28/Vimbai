<!-- Capability decision context; planned design only, no implementation claimed. -->

# Ownership

This file owns capability decision context at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Resolve current Book and profile cut; no unrelated scope borrowing.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Capability decision context
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant capability context evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and capability decision context evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCapabilityContextEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Resolve current Book and profile cut; no unrelated scope borrowing. Verify no new execution or external publication.
