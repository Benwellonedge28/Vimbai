<!-- Discovery owner provenance observation; planned design only, no implementation claimed. -->

# Ownership

This file owns discovery owner provenance observation for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Registration result needs durable owner receipt independent of transport.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Discovery owner provenance observation
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped provenance records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating discovery owner provenance observation.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteProvenanceEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Registration result needs durable owner receipt independent of transport. No external or owner state changes.
