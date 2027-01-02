<!-- Profile schema evidence view; planned design only, no implementation claimed. -->

# Ownership

This file owns profile schema evidence view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Legacy Nonprofit remains historic, not relabelled.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Profile schema evidence view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped schema migration records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating profile schema evidence view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteSchemaMigrationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Legacy Nonprofit remains historic, not relabelled. No external or owner state changes.

## As built, 2027-01-02

Built in `schema_migration.rs`. Tested by `a_nonprofit_stays_a_nonprofit`.
