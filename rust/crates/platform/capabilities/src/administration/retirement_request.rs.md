<!-- Retirement request metadata view; planned design only, no implementation claimed. -->

# Ownership

This file owns retirement request metadata view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

A historical request does not prove effective capability withdrawal.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Retirement request metadata view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped retirement request records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating retirement request metadata view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteRetirementRequestEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: A historical request does not prove effective capability withdrawal. No external or owner state changes.
