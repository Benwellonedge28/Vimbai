<!-- Coverage by reported cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns coverage by reported cutoff at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

March view remains unchanged after April correction.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Coverage by reported cutoff
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant coverage summary evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and coverage by reported cutoff evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCoverageSummaryEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: March view remains unchanged after April correction. Verify no new execution or external publication.
