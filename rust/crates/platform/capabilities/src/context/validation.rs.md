<!-- Context proof validation; planned design only, no implementation claimed. -->

# Ownership

This file owns context proof validation at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Insufficient scope denies metadata despite premium and ready provider.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Context proof validation
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant validation evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and context proof validation evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteValidationEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Insufficient scope denies metadata despite premium and ready provider. Verify no new execution or external publication.
