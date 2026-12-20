<!-- Scoped duplication; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped duplication.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

same operation changed payload conflicts; name is not identity

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Scoped duplication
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

**Proposed; NotRun.** Equal titles across Books do not collapse entries
