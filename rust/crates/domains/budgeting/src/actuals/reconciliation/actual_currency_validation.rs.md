<!-- Actual valuation basis validation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for actual valuation basis validation.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

native currencies remain distinct; approved quote supports a separately tagged view only

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Actual valuation basis validation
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

**Proposed; NotRun.** USD100/EUR100 not comparable as raw sum, quote1.20 yields220 projection
