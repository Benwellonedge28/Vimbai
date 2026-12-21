<!-- Projected exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for projected exposure.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

preserve projected range and observed trigger evidence separately

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Projected exposure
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

**Proposed; NotRun.** Projected5–15 is not actual10
