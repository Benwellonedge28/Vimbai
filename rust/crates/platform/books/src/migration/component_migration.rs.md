<!-- Component migration evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns component migration evidence for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Comparing same counts without stable component mappings is unresolved.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Component migration evidence
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped component migration records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating component migration evidence.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteComponentMigrationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Comparing same counts without stable component mappings is unresolved. No external or owner state changes.

## As built, 2027-01-02

Built in `component_migration.rs`. Tested by `a_component_without_a_mapping_is_unresolved`.
