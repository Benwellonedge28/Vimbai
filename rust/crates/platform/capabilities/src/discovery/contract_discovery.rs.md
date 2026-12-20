<!-- Capability contract inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns capability contract inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Discovered descriptor is not a registered approved provider.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Capability contract inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped contract discovery records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating capability contract inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteContractDiscoveryEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Discovered descriptor is not a registered approved provider. No external or owner state changes.
