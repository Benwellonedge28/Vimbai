<!-- Book profile definition inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns book profile definition inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Personal Household Community Hustle Sole Trader Company retain distinct IDs.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Book profile definition inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped definitions records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating book profile definition inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteDefinitionsEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Personal Household Community Hustle Sole Trader Company retain distinct IDs. No external or owner state changes.

## As built, 2027-01-02

Built in `definitions.rs`. Tested by `six_definitions_keep_six_ids`.
