<!-- Registry revision index; planned design only, no implementation claimed. -->

# Ownership

This file owns registry revision index for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

When Book profile changes, revision-qualified snapshots stay separate.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Registry revision index
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped registry revision records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating registry revision index.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteRegistryRevisionEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: When Book profile changes, revision-qualified snapshots stay separate. No external or owner state changes.
