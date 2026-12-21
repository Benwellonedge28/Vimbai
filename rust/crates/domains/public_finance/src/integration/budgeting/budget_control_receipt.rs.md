<!-- Spending evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for spending evidence.

# Does not own

This file does not own payment execution, ledger posting or owner authority.

# Invariants

bind original operation to independent owner outcome; no receipt means unverified

# Integration

~~~text
Scoped source evidence and approved edition
   ↓
Spending evidence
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

**Proposed; NotRun.** USD30 moves committed to spent once after proof
