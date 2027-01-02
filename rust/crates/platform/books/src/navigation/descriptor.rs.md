<!-- Book home screen descriptors; planned design only, no implementation claimed. -->

# Ownership

This file owns book home screen descriptors for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Use single shared projection keyed to authorized Book.

# Integration

~~~text
Scoped book home screen descriptors evidence
   ↓
Book home screen descriptors
   ↓
Book view restricted to book home screen descriptors
~~~

# Scalability

Load only the required keyed book home screen descriptors rows at the requested cutoff.

# Determinism

Pin scope and version for book home screen descriptors and retain old Book revisions.

# Resource safety

Do not expose book home screen descriptors rows from a foreign Book or act on missing evidence.

# Errors

MissingDescriptorEvidence, WrongBook.

# Serialization

Version book home screen descriptors with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Display both authorized Personal and Household context without combining their records.

## As built, 2027-01-02

Built in `descriptor.rs`. Tested by `only_an_authorised_person_gets_the_view`.
