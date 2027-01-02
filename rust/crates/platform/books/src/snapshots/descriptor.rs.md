<!-- Scoped snapshot provenance projection; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped snapshot provenance projection for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

An archive metadata record is not complete captured evidence.

# Integration

~~~text
Scoped scoped snapshot provenance projection evidence
   ↓
Scoped snapshot provenance projection
   ↓
Book view restricted to scoped snapshot provenance projection
~~~

# Scalability

Load only the required keyed scoped snapshot provenance projection rows at the requested cutoff.

# Determinism

Pin scope and version for scoped snapshot provenance projection and retain old Book revisions.

# Resource safety

Do not expose scoped snapshot provenance projection rows from a foreign Book or act on missing evidence.

# Errors

MissingDescriptorEvidence, WrongBook.

# Serialization

Version scoped snapshot provenance projection with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Incomplete archive bytes present metadata only and no eligible historical view.

## As built, 2027-01-02

Built in `descriptor.rs`. Tested by `a_descriptor_is_not_captured_evidence`.
