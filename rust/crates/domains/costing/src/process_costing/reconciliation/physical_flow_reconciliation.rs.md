<!-- Physical versus valuation flow; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for physical versus valuation flow.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

retain physical completed/WIP/loss counts separately from equivalent-unit valuation

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Physical versus valuation flow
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

**Proposed; NotRun.** 10 inputs =7 completed+2 WIP+1 loss
