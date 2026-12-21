<!-- Scoped capability inspection; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped capability inspection for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Descriptor exists while provider remains unresolved.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Scoped capability inspection
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped inspection records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating scoped capability inspection.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteInspectionEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Descriptor exists while provider remains unresolved. No external or owner state changes.
