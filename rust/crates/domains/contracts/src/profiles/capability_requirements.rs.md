<!-- Draft eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for draft eligibility.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

allow only supported scoped profile; do not imply execution

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Draft eligibility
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

**Proposed; NotRun.** Unmapped Hustle blocked, Personal draft permitted only
