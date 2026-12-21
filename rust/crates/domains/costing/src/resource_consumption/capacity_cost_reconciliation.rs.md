<!-- Capacity-limit work evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capacity-limit work evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

link actual measured capacity to advisory scalar and explicit unresolved plan shortfall

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Capacity-limit work evidence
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

**Proposed; NotRun.** 12 units at one hour each vs10 hours yields2-unit gap
