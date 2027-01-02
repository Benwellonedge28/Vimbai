<!-- Scoped migration reconciliation view; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped migration reconciliation view for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Equal Book counts with wrong owners block status promotion.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Scoped migration reconciliation view
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped reconciliation records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating scoped migration reconciliation view.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteReconciliationEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Equal Book counts with wrong owners block status promotion. No external or owner state changes.

## As built, 2027-01-02

Built in `reconciliation.rs`. Tested by `equal_counts_with_wrong_owners_are_blocked`.
