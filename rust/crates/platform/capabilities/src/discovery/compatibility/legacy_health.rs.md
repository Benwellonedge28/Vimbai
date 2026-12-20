<!-- Legacy health observation; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy health observation for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Unknown health preserves old label only, not readiness.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Legacy health observation
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped legacy health records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating legacy health observation.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteLegacyHealthEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Unknown health preserves old label only, not readiness. No external or owner state changes.
