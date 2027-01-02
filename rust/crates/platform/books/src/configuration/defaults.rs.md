<!-- Scoped profile defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped profile defaults for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Defaults are presentation inputs rather than grants.

# Integration

~~~text
Scoped scoped profile defaults evidence
   ↓
Scoped profile defaults
   ↓
Book view restricted to scoped profile defaults
~~~

# Scalability

Load only the required keyed scoped profile defaults rows at the requested cutoff.

# Determinism

Pin scope and version for scoped profile defaults and retain old Book revisions.

# Resource safety

Do not expose scoped profile defaults rows from a foreign Book or act on missing evidence.

# Errors

MissingDefaultsEvidence, WrongBook.

# Serialization

Version scoped profile defaults with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** A default Household view cannot expose Personal Basic records.

## As built, 2027-01-02

Built in `defaults.rs`. Tested by `defaults_are_display_choices_for_every_profile`.
