<!-- Proposed edition migration inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns proposed edition migration inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Keep rejected candidate scope addressable but inactive.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
Proposed edition migration inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped migration plan records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating proposed edition migration inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteMigrationPlanEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep rejected candidate scope addressable but inactive. No external or owner state changes.
