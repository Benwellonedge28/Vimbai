<!-- Migration intent history; planned design only, no implementation claimed. -->

# Ownership

This file owns migration intent history for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Ambiguous Business remains unresolved even if requested target is Company.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Migration intent history
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped request records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating migration intent history.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteRequestEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Ambiguous Business remains unresolved even if requested target is Company. No external or owner state changes.

## As built, 2027-01-02

Built in `request.rs`. Tested by `business_is_not_company_by_request_alone`.
