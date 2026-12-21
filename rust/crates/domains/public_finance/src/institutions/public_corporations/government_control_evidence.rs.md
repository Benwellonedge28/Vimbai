<!-- Reporting control proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reporting control proof.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

validate institution and counterparty boundaries independent of equal totals

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Reporting control proof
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

**Proposed; NotRun.** Wrong party blocks cutover
