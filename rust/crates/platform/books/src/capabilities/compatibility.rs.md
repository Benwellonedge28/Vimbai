<!-- Case-compatible versions; planned design only, no implementation claimed. -->

# Ownership

This file owns case-compatible versions for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Do not route unknown current schema into legacy action implicitly.

# Integration

~~~text
Scoped case-compatible versions evidence
   ↓
Case-compatible versions
   ↓
Book view restricted to case-compatible versions
~~~

# Scalability

Load only the required keyed case-compatible versions rows at the requested cutoff.

# Determinism

Pin scope and version for case-compatible versions and retain old Book revisions.

# Resource safety

Do not expose case-compatible versions rows from a foreign Book or act on missing evidence.

# Errors

MissingCompatibilityEvidence, WrongBook.

# Serialization

Version case-compatible versions with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Old client can display supported Household capability without receiving an unsupported action.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `an_unknown_newer_version_is_refused_not_downgraded`.
