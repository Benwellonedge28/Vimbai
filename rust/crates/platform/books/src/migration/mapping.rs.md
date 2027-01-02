<!-- Stable Book mapping inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns stable book mapping inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Foreign owner IDs never match by names or totals.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Stable Book mapping inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped mapping records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating stable book mapping inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteMappingEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Foreign owner IDs never match by names or totals. No external or owner state changes.

## As built, 2027-01-02

Built in `mapping.rs`. Tested by `a_name_alike_is_not_a_match`.
