<!-- Dependency readiness disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns dependency readiness disclosure for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Missing downstream owner yields unavailable instead of blanket enablement.

# Integration

~~~text
Scoped dependency readiness disclosure evidence
   ↓
Dependency readiness disclosure
   ↓
Book view restricted to dependency readiness disclosure
~~~

# Scalability

Load only the required keyed dependency readiness disclosure rows at the requested cutoff.

# Determinism

Pin scope and version for dependency readiness disclosure and retain old Book revisions.

# Resource safety

Do not expose dependency readiness disclosure rows from a foreign Book or act on missing evidence.

# Errors

MissingDependenciesEvidence, WrongBook.

# Serialization

Version dependency readiness disclosure with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Company reporting capability cannot bypass unavailable data owner.

## As built, 2027-01-02

Built in `dependencies.rs`. Tested by `a_missing_owner_makes_it_unavailable`.
