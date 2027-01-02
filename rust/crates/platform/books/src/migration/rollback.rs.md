<!-- Historical backout status; planned design only, no implementation claimed. -->

# Ownership

This file owns historical backout status for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Record block outcome without deleting prior qualified records.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Historical backout status
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped rollback records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating historical backout status.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteRollbackEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Record block outcome without deleting prior qualified records. No external or owner state changes.

## As built, 2027-01-02

Built in `rollback.rs`. Tested by `a_rollback_keeps_what_was_verified`.
