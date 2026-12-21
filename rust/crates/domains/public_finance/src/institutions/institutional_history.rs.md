<!-- Historical mandate view; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for historical mandate view.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

freeze historical mandate without renewing operative power

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Historical mandate view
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

**Proposed; NotRun.** F1 decision retained after expiry; new request denied
