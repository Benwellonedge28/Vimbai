<!-- Scoped preference overrides; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped preference overrides for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Presentation override must not widen data visibility.

# Integration

~~~text
Scoped scoped preference overrides evidence
   ↓
Scoped preference overrides
   ↓
Book view restricted to scoped preference overrides
~~~

# Scalability

Load only the required keyed scoped preference overrides rows at the requested cutoff.

# Determinism

Pin scope and version for scoped preference overrides and retain old Book revisions.

# Resource safety

Do not expose scoped preference overrides rows from a foreign Book or act on missing evidence.

# Errors

MissingOverridesEvidence, WrongBook.

# Serialization

Version scoped preference overrides with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Community home choice leaves restricted access untouched.

## As built, 2027-01-02

Built in `overrides.rs`. Tested by `an_override_cannot_widen_visibility`.
