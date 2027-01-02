<!-- Historical Book relationship; planned design only, no implementation claimed. -->

# Ownership

This file owns historical book relationship for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Link proposed predecessor/successor without combining authority.

# Integration

~~~text
Scoped historical book relationship evidence
   ↓
Historical Book relationship
   ↓
Book view restricted to historical book relationship
~~~

# Scalability

Load only the required keyed historical book relationship rows at the requested cutoff.

# Determinism

Pin scope and version for historical book relationship and retain old Book revisions.

# Resource safety

Do not expose historical book relationship rows from a foreign Book or act on missing evidence.

# Errors

MissingRelationEvidence, WrongBook.

# Serialization

Version historical book relationship with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Hustle-to-Company relationship is not asset transfer.

## As built, 2027-01-02

Built in `relation.rs`. Tested by `a_relation_links_but_does_not_combine`.
