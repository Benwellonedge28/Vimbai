<!-- Discovery evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns discovery evidence cut for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Book mismatch leaves out stale cached context.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Discovery evidence cut
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped discovery context records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating discovery evidence cut.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteDiscoveryContextEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Book mismatch leaves out stale cached context. No external or owner state changes.
