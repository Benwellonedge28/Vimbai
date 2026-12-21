<!-- Programme restriction; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for programme restriction.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

assign only to matching programme and preserve residual

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Programme restriction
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

**Proposed; NotRun.** 60 plus30 out of100 leaves10
