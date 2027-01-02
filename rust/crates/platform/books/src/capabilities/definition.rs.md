<!-- Capability specification; planned design only, no implementation claimed. -->

# Ownership

This file owns capability specification for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Distinguish owner support, product policy and current authority.

# Integration

~~~text
Scoped capability specification evidence
   ↓
Capability specification
   ↓
Book view restricted to capability specification
~~~

# Scalability

Load only the required keyed capability specification rows at the requested cutoff.

# Determinism

Pin scope and version for capability specification and retain old Book revisions.

# Resource safety

Do not expose capability specification rows from a foreign Book or act on missing evidence.

# Errors

MissingDefinitionEvidence, WrongBook.

# Serialization

Version capability specification with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Personal Basic excludes new budgeting and analysis even if supported by engine.

## As built, 2027-01-02

Built in `definition.rs`. Tested by `being_offered_is_not_being_supported`.
