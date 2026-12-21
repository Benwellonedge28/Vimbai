<!-- Settlement proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for settlement proof.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

bind exact obligation, request, owner receipt and Book, separate posting

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Settlement proof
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

**Proposed; NotRun.** Foreign USD30 match fails
