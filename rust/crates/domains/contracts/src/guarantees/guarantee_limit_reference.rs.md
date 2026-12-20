<!-- Limit proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for limit proof.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

bind ceiling to obligation and operative revision; unrelated collateral cannot alter it

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Limit proof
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

**Proposed; NotRun.** USD100 A stays 100 after collateral B replaced
