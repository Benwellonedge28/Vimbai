<!-- Typed profile transition relationship; planned design only, no implementation claimed. -->

# Ownership

This file owns typed profile transition relationship for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Same Book profile change distinct from separately created Book.

# Integration

~~~text
Scoped typed profile transition relationship evidence
   ↓
Typed profile transition relationship
   ↓
Book view restricted to typed profile transition relationship
~~~

# Scalability

Load only the required keyed typed profile transition relationship rows at the requested cutoff.

# Determinism

Pin scope and version for typed profile transition relationship and retain old Book revisions.

# Resource safety

Do not expose typed profile transition relationship rows from a foreign Book or act on missing evidence.

# Errors

MissingRelationTypeEvidence, WrongBook.

# Serialization

Version typed profile transition relationship with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Return distinct relation types for reviewed transitions without automatic migration.

## As built, 2027-01-02

Built in `relation_type.rs`. Tested by `a_type_change_is_not_a_new_related_book`.
