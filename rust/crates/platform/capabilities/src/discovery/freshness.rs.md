<!-- Observation freshness projection; planned design only, no implementation claimed. -->

# Ownership

This file owns observation freshness projection for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Return stale instead of current availability after profile revision.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Observation freshness projection
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped freshness records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating observation freshness projection.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteFreshnessEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Return stale instead of current availability after profile revision. No external or owner state changes.
