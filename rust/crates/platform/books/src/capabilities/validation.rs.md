<!-- Capability evidence consistency; planned design only, no implementation claimed. -->

# Ownership

This file owns capability evidence consistency for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Do not combine different Book IDs or incompatible cut revisions.

# Integration

~~~text
Scoped capability evidence consistency evidence
   ↓
Capability evidence consistency
   ↓
Book view restricted to capability evidence consistency
~~~

# Scalability

Load only the required keyed capability evidence consistency rows at the requested cutoff.

# Determinism

Pin scope and version for capability evidence consistency and retain old Book revisions.

# Resource safety

Do not expose capability evidence consistency rows from a foreign Book or act on missing evidence.

# Errors

MissingValidationEvidence, WrongBook.

# Serialization

Version capability evidence consistency with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Receipt from Community A cannot qualify Community B.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `two_books_or_two_revisions_are_not_combined`.
