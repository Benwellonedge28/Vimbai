<!-- Original Book inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns original book inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Compare exact source ID/owner pairs across all six profiles.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Original Book inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped source inventory records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating original book inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteSourceInventoryEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Compare exact source ID/owner pairs across all six profiles. No external or owner state changes.

## As built, 2027-01-02

Built in `source_inventory.rs`. Tested by `every_profile_and_tier_keeps_its_own_pairs`.
