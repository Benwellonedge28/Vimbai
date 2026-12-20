<!-- Consolidation perimeter; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for consolidation perimeter.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

check scoped counterparty and fiscal link before trusting totals

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Consolidation perimeter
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

**Proposed; NotRun.** Wrong loan counterparty blocks item
