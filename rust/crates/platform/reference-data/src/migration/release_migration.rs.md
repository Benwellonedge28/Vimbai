<!-- Release migration lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns release migration lineage for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Approved newer edition remains separate from historical report scope.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Release migration lineage
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped release migration records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating release migration lineage.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteReleaseMigrationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Approved newer edition remains separate from historical report scope. No external or owner state changes.
