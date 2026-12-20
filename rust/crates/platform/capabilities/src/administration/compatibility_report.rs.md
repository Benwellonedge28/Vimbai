<!-- Profile compatibility report; planned design only, no implementation claimed. -->

# Ownership

This file owns profile compatibility report for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Legacy full layout does not qualify current health.

# Integration

~~~text
Qualified capabilities inventory or administrative evidence
   ↓
Profile compatibility report
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped compatibility report records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating profile compatibility report.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteCompatibilityReportEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Legacy full layout does not qualify current health. No external or owner state changes.
