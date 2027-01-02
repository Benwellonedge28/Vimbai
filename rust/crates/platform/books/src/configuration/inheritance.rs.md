<!-- Configuration inheritance; planned design only, no implementation claimed. -->

# Ownership

This file owns configuration inheritance for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Do not inherit another Book's entitlement via shared owner.

# Integration

~~~text
Scoped configuration inheritance evidence
   ↓
Configuration inheritance
   ↓
Book view restricted to configuration inheritance
~~~

# Scalability

Load only the required keyed configuration inheritance rows at the requested cutoff.

# Determinism

Pin scope and version for configuration inheritance and retain old Book revisions.

# Resource safety

Do not expose configuration inheritance rows from a foreign Book or act on missing evidence.

# Errors

MissingInheritanceEvidence, WrongBook.

# Serialization

Version configuration inheritance with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Owner of Company and Sole Trader retains distinct configuration ancestry.

## As built, 2027-01-02

Built in `inheritance.rs`. Tested by `a_shared_owner_passes_on_display_not_entitlement`.
