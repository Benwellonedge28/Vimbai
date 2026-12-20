<!-- Activation request evidence view; planned design only, no implementation claimed. -->

# Ownership

This file owns activation request evidence view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Missing provider leaves request unavailable not executable.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Activation request evidence view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped activation request records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating activation request evidence view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteActivationRequestEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing provider leaves request unavailable not executable. No external or owner state changes.
