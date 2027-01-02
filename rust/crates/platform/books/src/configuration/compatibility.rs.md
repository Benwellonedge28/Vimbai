<!-- Configuration migration compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns configuration migration compatibility for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Equal counts do not establish matching ownership and configuration lineage.

# Integration

~~~text
Scoped configuration migration compatibility evidence
   ↓
Configuration migration compatibility
   ↓
Book view restricted to configuration migration compatibility
~~~

# Scalability

Load only the required keyed configuration migration compatibility rows at the requested cutoff.

# Determinism

Pin scope and version for configuration migration compatibility and retain old Book revisions.

# Resource safety

Do not expose configuration migration compatibility rows from a foreign Book or act on missing evidence.

# Errors

MissingCompatibilityEvidence, WrongBook.

# Serialization

Version configuration migration compatibility with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Swap Company and Sole Trader owner IDs and block import.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `equal_counts_under_other_owners_are_broken`.
