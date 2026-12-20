<!-- Billing basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for billing basis.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

bound input by separately accepted quantity not arrivals

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Billing basis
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

**Proposed; NotRun.** 10 due,9 arrived,7 accepted => at most7
