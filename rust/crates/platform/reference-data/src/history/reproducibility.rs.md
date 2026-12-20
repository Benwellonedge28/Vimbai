<!-- Report reconstruction evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns report reconstruction evidence at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Pin historical registry and known-date cutoff for replay.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Report reconstruction evidence
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant reproducibility evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and report reconstruction evidence evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteReproducibilityEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Pin historical registry and known-date cutoff for replay. Verify no new execution or external publication.
