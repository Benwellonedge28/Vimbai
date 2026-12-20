<!-- Application dedup; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for application dedup.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

check original operation and exact scoped source application; no amount-only joins

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Application dedup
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

**Proposed; NotRun.** Retry USD30 spend changes no amount
