<!-- Owner-scoped configuration reads; planned design only, no implementation claimed. -->

# Ownership

This file owns owner-scoped configuration reads for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Do not infer or mutate financial semantics.

# Integration

~~~text
Scoped owner-scoped configuration reads evidence
   ↓
Owner-scoped configuration reads
   ↓
Book view restricted to owner-scoped configuration reads
~~~

# Scalability

Load only the required keyed owner-scoped configuration reads rows at the requested cutoff.

# Determinism

Pin scope and version for owner-scoped configuration reads and retain old Book revisions.

# Resource safety

Do not expose owner-scoped configuration reads rows from a foreign Book or act on missing evidence.

# Errors

MissingSettingsEvidence, WrongBook.

# Serialization

Version owner-scoped configuration reads with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Read a Company's date display preference without modifying journal dates.
