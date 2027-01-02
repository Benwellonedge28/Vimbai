<!-- Configuration mapping verification; planned design only, no implementation claimed. -->

# Ownership

This file owns configuration mapping verification for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Unresolved legacy profiles stay unmapped rather than defaulting.

# Integration

~~~text
Scoped configuration mapping verification evidence
   ↓
Configuration mapping verification
   ↓
Book view restricted to configuration mapping verification
~~~

# Scalability

Load only the required keyed configuration mapping verification rows at the requested cutoff.

# Determinism

Pin scope and version for configuration mapping verification and retain old Book revisions.

# Resource safety

Do not expose configuration mapping verification rows from a foreign Book or act on missing evidence.

# Errors

MissingValidationEvidence, WrongBook.

# Serialization

Version configuration mapping verification with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Legacy Business remains unresolved where owner relationship is missing.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `an_unresolved_book_is_not_checked_as_personal`.
