<!-- Typed profile inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns typed profile inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Keep distinct Hustle and Sole Trader IDs and legacy unknown Business.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Typed profile inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped inventory records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating typed profile inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteInventoryEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep distinct Hustle and Sole Trader IDs and legacy unknown Business. No external or owner state changes.
