<!-- Permission proof context; planned design only, no implementation claimed. -->

# Ownership

This file owns permission proof context at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Pending approval cannot substitute for caller authority.

# Integration

~~~text
Versioned capabilities owner evidence
   ↓
Permission proof context
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant caller reference evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and permission proof context evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteCallerReferenceEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Pending approval cannot substitute for caller authority. Verify no new execution or external publication.
