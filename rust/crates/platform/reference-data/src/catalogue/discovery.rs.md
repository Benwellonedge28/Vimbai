<!-- Distinct source identity discovery; planned design only, no implementation claimed. -->

# Ownership

This file owns distinct source identity discovery at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Equal jurisdiction names never collapse source IDs.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Distinct source identity discovery
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant discovery evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and distinct source identity discovery evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteDiscoveryEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Equal jurisdiction names never collapse source IDs. Verify no new execution or external publication.
