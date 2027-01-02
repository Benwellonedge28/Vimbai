<!-- Migration qualification state; planned design only, no implementation claimed. -->

# Ownership

This file owns migration qualification state for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Old counts that match do not change migration state if owners crossed.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Migration qualification state
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped migration guard records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating migration qualification state.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteMigrationGuardEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Old counts that match do not change migration state if owners crossed. No external or owner state changes.

## As built, 2027-01-02

Built in `migration_guard.rs`. Tested by `crossed_owners_do_not_advance`.
