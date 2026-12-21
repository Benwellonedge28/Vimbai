<!-- Scoped catalogue reconciliation view; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped catalogue reconciliation view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Alias reassignment blocks cutover and lost receipt recovers original identity.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Scoped catalogue reconciliation view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped reconciliation records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating scoped catalogue reconciliation view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteReconciliationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Alias reassignment blocks cutover and lost receipt recovers original identity. No external or owner state changes.
