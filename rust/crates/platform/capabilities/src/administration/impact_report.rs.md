<!-- Scope-aware impact report; planned design only, no implementation claimed. -->

# Ownership

This file owns scope-aware impact report for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Changed Book profile reports cache invalidation rather than borrowing entitlement.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Scope-aware impact report
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped impact report records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating scope-aware impact report.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteImpactReportEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Changed Book profile reports cache invalidation rather than borrowing entitlement. No external or owner state changes.
