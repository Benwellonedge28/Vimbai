<!-- Snapshot component coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot component coverage for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Explicit absent components are reported as incomplete.

# Integration

~~~text
Scoped snapshot component coverage evidence
   ↓
Snapshot component coverage
   ↓
Book view restricted to snapshot component coverage
~~~

# Scalability

Load only the required keyed snapshot component coverage rows at the requested cutoff.

# Determinism

Pin scope and version for snapshot component coverage and retain old Book revisions.

# Resource safety

Do not expose snapshot component coverage rows from a foreign Book or act on missing evidence.

# Errors

MissingComponentInventoryEvidence, WrongBook.

# Serialization

Version snapshot component coverage with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Missing document or journal segment cannot be declared complete.

## As built, 2027-01-02

Built in `component_inventory.rs`. Tested by `an_absent_component_makes_it_incomplete`.
