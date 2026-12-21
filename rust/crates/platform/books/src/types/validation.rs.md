<!-- Profile input validation; planned design only, no implementation claimed. -->

# Ownership

This file owns profile input validation for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Reject unknown profile and conflicting aliases.

# Integration

~~~text
Scoped profile input validation evidence
   ↓
Profile input validation
   ↓
Book view restricted to profile input validation
~~~

# Scalability

Load only the required keyed profile input validation rows at the requested cutoff.

# Determinism

Pin scope and version for profile input validation and retain old Book revisions.

# Resource safety

Do not expose profile input validation rows from a foreign Book or act on missing evidence.

# Errors

MissingValidationEvidence, WrongBook.

# Serialization

Version profile input validation with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Two configurations claiming Household alias require correction.
