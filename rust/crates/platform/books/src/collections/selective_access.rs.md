<!-- Scoped collection status view; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped collection status view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Revoked member cannot regain document visibility through restored local collection.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Scoped collection status view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped selective access records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating scoped collection status view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteSelectiveAccessEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Revoked member cannot regain document visibility through restored local collection. No external or owner state changes.

## As built, 2027-01-02

Built in `selective_access.rs`. Tested by `a_restored_copy_does_not_readmit_a_removed_member`.
