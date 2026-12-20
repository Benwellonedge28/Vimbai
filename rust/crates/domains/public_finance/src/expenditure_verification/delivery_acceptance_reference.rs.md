<!-- Acceptance linkage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for acceptance linkage.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

verify authority receipt per delivered milestone before qualification

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Acceptance linkage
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

**Proposed; NotRun.** 3 approved but 2 accepted gives only2
