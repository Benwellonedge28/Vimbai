<!-- Typed reference catalogue filters; planned design only, no implementation claimed. -->

# Ownership

This file owns typed reference catalogue filters at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Unsupported currency stays unsupported instead of assuming decimals.

# Integration

~~~text
Versioned reference-data owner evidence
   ↓
Typed reference catalogue filters
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant filters evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and typed reference catalogue filters evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteFiltersEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Unsupported currency stays unsupported instead of assuming decimals. Verify no new execution or external publication.
