<!-- Migration version ancestry view; planned design only, no implementation claimed. -->

# Ownership

This file owns migration version ancestry view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

New Company cannot inherit old Book debts merely through successor linkage.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Migration version ancestry view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped version migration records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating migration version ancestry view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteVersionMigrationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: New Company cannot inherit old Book debts merely through successor linkage. No external or owner state changes.

## As built, 2027-01-02

Built in `version_migration.rs`. Tested by `a_successor_takes_no_debts`.
