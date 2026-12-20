<!-- Health and layout separation; planned design only, no implementation claimed. -->

# Ownership

This file owns health and layout separation for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Format-compatible legacy response still not healthy proof.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Health and layout separation
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped registry health records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating health and layout separation.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteRegistryHealthEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Format-compatible legacy response still not healthy proof. No external or owner state changes.
