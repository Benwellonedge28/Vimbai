<!-- Resolution reason history; planned design only, no implementation claimed. -->

# Ownership

This file owns resolution reason history for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Stale cached snapshot cannot qualify other Book grant.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Resolution reason history
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped resolution trace records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating resolution reason history.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteResolutionTraceEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Stale cached snapshot cannot qualify other Book grant. No external or owner state changes.
