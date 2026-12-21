<!-- Idle capacity evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for idle capacity evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

derive only from qualified comparable capacity and actual activity; zero denominator cannot produce a rate

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Idle capacity evidence
   ↓
Administrative Costing readers and qualification gate
~~~

# Scalability

Page scoped evidence against fixed coverage; never treat limits as totals.

# Determinism

Pin exact IDs, currency, basis, revision and effective cut.

# Resource safety

Use exact values; cancellation or unknown confirmation never repeats an effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or Incomplete as applicable.

# Serialization

Versioned scoped IDs, explicit evidence status and exact values.

# Testing

**Proposed; NotRun.** When all28000 machine-hours observed, no idle on complete fixture; zero capacity gives undefined
