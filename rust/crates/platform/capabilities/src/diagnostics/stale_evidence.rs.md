<!-- Staleness diagnostic; planned design only, no implementation claimed. -->

# Ownership

This file owns staleness diagnostic at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Cached screenshot cannot imply current entitlement.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Staleness diagnostic
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant stale evidence evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and staleness diagnostic evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteStaleEvidenceEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Cached screenshot cannot imply current entitlement. Verify no new execution or external publication.
