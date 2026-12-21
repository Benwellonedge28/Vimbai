<!-- Quarantine decision request view; planned design only, no implementation claimed. -->

# Ownership

This file owns quarantine decision request view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Independent package-range absence cannot become valid activation.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Quarantine decision request view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped quarantine request records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating quarantine decision request view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteQuarantineRequestEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Independent package-range absence cannot become valid activation. No external or owner state changes.
