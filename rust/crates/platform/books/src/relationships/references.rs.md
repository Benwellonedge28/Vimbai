<!-- Scoped history reference mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped history reference mapping for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Every source Book must be matched by immutable target identity.

# Integration

~~~text
Scoped scoped history reference mapping evidence
   ↓
Scoped history reference mapping
   ↓
Book view restricted to scoped history reference mapping
~~~

# Scalability

Load only the required keyed scoped history reference mapping rows at the requested cutoff.

# Determinism

Pin scope and version for scoped history reference mapping and retain old Book revisions.

# Resource safety

Do not expose scoped history reference mapping rows from a foreign Book or act on missing evidence.

# Errors

MissingReferencesEvidence, WrongBook.

# Serialization

Version scoped history reference mapping with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Crossed owner refs at matching counts block activation.

## As built, 2027-01-02

Built in `references.rs`. Tested by `a_missing_target_is_reported_by_source`.
