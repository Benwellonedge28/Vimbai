<!-- Frozen discovery result; planned design only, no implementation claimed. -->

# Ownership

This file owns frozen discovery result for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Keep pre-change snapshot readable only as historical evidence.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Frozen discovery result
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped discovery snapshot records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating frozen discovery result.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteDiscoverySnapshotEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep pre-change snapshot readable only as historical evidence. No external or owner state changes.
