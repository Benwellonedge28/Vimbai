<!-- Alias identity preservation; planned design only, no implementation claimed. -->

# Ownership

This file owns alias identity preservation for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Do not accept new owner under unchanged alias counts.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Alias identity preservation
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped identifier migration records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating alias identity preservation.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteIdentifierMigrationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Do not accept new owner under unchanged alias counts. No external or owner state changes.
