<!-- Invoice evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for invoice evidence.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

invoice existence cannot substitute for owner journal

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Invoice evidence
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

**Proposed; NotRun.** Invoice and approval with no posting stays unverified
