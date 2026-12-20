<!-- Exact administrative allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact administrative allocation.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

retain source exact Money and allocated portion under approved rounding basis; no posting

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Exact administrative allocation
   ↓
Administrative Budgeting readers and qualification gate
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

**Proposed; NotRun.** 100.01 equal weights leaves 33.34,33.34,33.33
