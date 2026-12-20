<!-- Organization-bound visibility; planned design only, no implementation claimed. -->

# Ownership

This file owns organization-bound visibility at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

An unrelated organization actor cannot inherit a premium scope.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Organization-bound visibility
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant organisation reference evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and organization-bound visibility evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteOrganisationReferenceEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: An unrelated organization actor cannot inherit a premium scope. Verify no new execution or external publication.
