<!-- Reference dataset local-use and export scopes differ; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified dataset-use constraints versus purpose.

# Does not own

This file does not own defining legal terms or publishing bytes.

# Invariants

Local-use eligibility does not permit redistribution, export or previews. Require current edition-specific purpose and audience evidence, including dependency constraints; viewer metadata permission is separate.

# Integration

~~~text
Approved constraint and scoped export request
   ↓
Reference dataset local-use and export scopes differ
   ↓
Distribution planner
~~~

# Scalability

Page dependencies at pinned scope.

# Determinism

Pin requested purpose, recipient scope and edition.

# Resource safety

Deny unresolved scope without leaking package payload.

# Errors

LocalOnly, ScopeMismatch, ConstraintUnknown.

# Serialization

Package and edition, purpose and constraint revision.

# Testing

**Proposed; NotRun.** Operator can read metadata on locally licensed package but cannot export contents.
