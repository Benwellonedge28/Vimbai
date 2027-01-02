<!-- Deterministic profile settings projection; planned design only, no implementation claimed. -->

# Ownership

This file owns deterministic profile settings projection for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Choose settings at named revision and do not rewrite past display.

# Integration

~~~text
Scoped deterministic profile settings projection evidence
   ↓
Deterministic profile settings projection
   ↓
Book view restricted to deterministic profile settings projection
~~~

# Scalability

Load only the required keyed deterministic profile settings projection rows at the requested cutoff.

# Determinism

Pin scope and version for deterministic profile settings projection and retain old Book revisions.

# Resource safety

Do not expose deterministic profile settings projection rows from a foreign Book or act on missing evidence.

# Errors

MissingResolutionEvidence, WrongBook.

# Serialization

Version deterministic profile settings projection with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Restore older Hustle layout without changing current enrollment or profile.

## As built, 2027-01-02

Built in `resolution.rs`. Tested by `a_later_change_does_not_rewrite_an_earlier_view`.
