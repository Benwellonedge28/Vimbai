<!-- Physical receipt vs acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for physical receipt vs acceptance.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

separate receipt, acceptance and handover evidence

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Physical receipt vs acceptance
   ↓
Authorized administrative readers
~~~

# Scalability

Page matching scoped evidence at a fixed cut.

# Determinism

Pin source, scope and governing edition.

# Resource safety

Preserve prior durable outcomes on cancellation or missing evidence.

# Errors

WrongScope, EvidenceMissing, Incomplete or ReplayConflict.

# Serialization

Versioned exact values, scoped references and explicit proof status.

# Testing

**Proposed; NotRun.** Two independent acceptance milestones only, no inferred handover
