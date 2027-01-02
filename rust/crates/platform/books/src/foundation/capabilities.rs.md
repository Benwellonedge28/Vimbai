<!-- Core capability descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns core capability descriptor for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Keep the declaration neutral across launch Books.

# Integration

~~~text
Scoped core capability descriptor evidence
   ↓
Core capability descriptor
   ↓
Book view restricted to core capability descriptor
~~~

# Scalability

Load only the required keyed core capability descriptor rows at the requested cutoff.

# Determinism

Pin scope and version for core capability descriptor and retain old Book revisions.

# Resource safety

Do not expose core capability descriptor rows from a foreign Book or act on missing evidence.

# Errors

MissingCapabilitiesEvidence, WrongBook.

# Serialization

Version core capability descriptor with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Register six profiles against shared compatibility types without implicit grants.

## As built, 2027-01-02

Built in `capabilities.rs`. Tested by `a_new_declaration_is_neutral_across_the_launch_books`.
