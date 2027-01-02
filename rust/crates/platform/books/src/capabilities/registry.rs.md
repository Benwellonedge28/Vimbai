<!-- Capability registry lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns capability registry lookup for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Versioned capability IDs do not change with Book profile label.

# Integration

~~~text
Scoped capability registry lookup evidence
   ↓
Capability registry lookup
   ↓
Book view restricted to capability registry lookup
~~~

# Scalability

Load only the required keyed capability registry lookup rows at the requested cutoff.

# Determinism

Pin scope and version for capability registry lookup and retain old Book revisions.

# Resource safety

Do not expose capability registry lookup rows from a foreign Book or act on missing evidence.

# Errors

MissingRegistryEvidence, WrongBook.

# Serialization

Version capability registry lookup with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Same label for Company and Community never aliases separate capability IDs.

## As built, 2027-01-02

Built in `registry.rs`. Tested by `a_change_is_a_new_version_beside_the_old`.
