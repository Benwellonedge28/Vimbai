<!-- Activation request evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns activation request evidence for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Missing final package chunk leaves previous edition active.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Activation request evidence
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped activation request records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating activation request evidence.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteActivationRequestEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing final package chunk leaves previous edition active. No external or owner state changes.
