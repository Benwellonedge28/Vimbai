<!-- Qualified collection comparison status; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified collection comparison status for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Matching counts do not suffice after source owner swap.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Qualified collection comparison status
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped verification records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating qualified collection comparison status.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteVerificationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Matching counts do not suffice after source owner swap. No external or owner state changes.

## As built, 2027-01-02

Built in `verification.rs`. Tested by `swapped_owners_do_not_verify`.
