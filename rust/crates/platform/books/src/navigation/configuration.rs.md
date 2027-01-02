<!-- Profile layout configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns profile layout configuration for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Preserve profile-specific preferences without embedding downstream behavior.

# Integration

~~~text
Scoped profile layout configuration evidence
   ↓
Profile layout configuration
   ↓
Book view restricted to profile layout configuration
~~~

# Scalability

Load only the required keyed profile layout configuration rows at the requested cutoff.

# Determinism

Pin scope and version for profile layout configuration and retain old Book revisions.

# Resource safety

Do not expose profile layout configuration rows from a foreign Book or act on missing evidence.

# Errors

MissingConfigurationEvidence, WrongBook.

# Serialization

Version profile layout configuration with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Community layout change does not alter donor restrictions.

## As built, 2027-01-02

Built in `configuration.rs`. Tested by `pins_are_kept_per_book`.
