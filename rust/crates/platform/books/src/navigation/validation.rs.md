<!-- Navigation projection validation; planned design only, no implementation claimed. -->

# Ownership

This file owns navigation projection validation for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Reject obsolete destination tied to foreign or unsupported Book schema.

# Integration

~~~text
Scoped navigation projection validation evidence
   ↓
Navigation projection validation
   ↓
Book view restricted to navigation projection validation
~~~

# Scalability

Load only the required keyed navigation projection validation rows at the requested cutoff.

# Determinism

Pin scope and version for navigation projection validation and retain old Book revisions.

# Resource safety

Do not expose navigation projection validation rows from a foreign Book or act on missing evidence.

# Errors

MissingValidationEvidence, WrongBook.

# Serialization

Version navigation projection validation with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Switch from Hustle to Company without carrying over disabled buttons.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `a_foreign_or_obsolete_destination_is_refused`.
