<!-- Stable dataset identity descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns stable dataset identity descriptor at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Similar name describes no equivalence without evidence.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Stable dataset identity descriptor
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant descriptor evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and stable dataset identity descriptor evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteDescriptorEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Similar name describes no equivalence without evidence. Verify no new execution or external publication.
