<!-- Provider eligibility reference; planned design only, no implementation claimed. -->

# Ownership

This file owns provider eligibility reference at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Resolve provider identity and approval independently of descriptor.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Provider eligibility reference
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant provider evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and provider eligibility reference evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteProviderEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Resolve provider identity and approval independently of descriptor. Verify no new execution or external publication.
