<!-- Read-only migration checkpoints; planned design only, no implementation claimed. -->

# Ownership

This file owns read-only migration checkpoints for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Interrupted prequalification remains pending and keeps prior books readable.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Read-only migration checkpoints
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped checkpoints records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating read-only migration checkpoints.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteCheckpointsEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Interrupted prequalification remains pending and keeps prior books readable. No external or owner state changes.

## As built, 2027-01-02

Built in `checkpoints.rs`. Tested by `an_interrupted_run_stays_pending`.
