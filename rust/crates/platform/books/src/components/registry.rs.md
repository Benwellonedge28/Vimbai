<!-- Component inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns component inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

A registered component is not proof of its bytes being present in archive.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Component inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped registry records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating component inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteRegistryEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: A registered component is not proof of its bytes being present in archive. No external or owner state changes.

## As built, 2027-01-02

Built in `registry.rs`. Tested by `registered_is_not_present_in_an_archive`.
