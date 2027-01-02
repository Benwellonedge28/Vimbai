<!-- Relationship identity checks; planned design only, no implementation claimed. -->

# Ownership

This file owns relationship identity checks for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Reject mapping by labels or unrelated historical similarity.

# Integration

~~~text
Scoped relationship identity checks evidence
   ↓
Relationship identity checks
   ↓
Book view restricted to relationship identity checks
~~~

# Scalability

Load only the required keyed relationship identity checks rows at the requested cutoff.

# Determinism

Pin scope and version for relationship identity checks and retain old Book revisions.

# Resource safety

Do not expose relationship identity checks rows from a foreign Book or act on missing evidence.

# Errors

MissingValidationEvidence, WrongBook.

# Serialization

Version relationship identity checks with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Distinct Community and Household ID cannot share imported relationship solely by owner name.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `a_relation_by_likeness_is_refused`.
