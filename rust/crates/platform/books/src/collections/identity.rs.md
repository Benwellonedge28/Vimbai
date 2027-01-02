<!-- Collection identity mapping proof; planned design only, no implementation claimed. -->

# Ownership

This file owns collection identity mapping proof for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Two same-size collections with crossed owners fail reconciliation.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Collection identity mapping proof
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped identity records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating collection identity mapping proof.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteIdentityEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Two same-size collections with crossed owners fail reconciliation. No external or owner state changes.

## As built, 2027-01-02

Built in `identity.rs`. Tested by `crossed_owners_fail_even_with_equal_sizes`.
