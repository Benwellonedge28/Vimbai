<!-- License constraints projection; planned design only, no implementation claimed. -->

# Ownership

This file owns license constraints projection for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Local permission does not allow export or publication.

# Integration

~~~text
Qualified reference-data inventory or administrative evidence
   ↓
License constraints projection
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped licensing report records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating license constraints projection.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteLicensingReportEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Local permission does not allow export or publication. No external or owner state changes.
