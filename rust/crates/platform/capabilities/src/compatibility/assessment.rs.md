<!-- Coverage assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns coverage assessment at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Registered descriptor without provider remains unavailable.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Coverage assessment
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant assessment evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and coverage assessment evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteAssessmentEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Registered descriptor without provider remains unavailable. Verify no new execution or external publication.
