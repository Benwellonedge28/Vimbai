<!-- Driver identity parity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for driver identity parity.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

check exact driver owner revision and allocated recipient identity, not equal totals

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Driver identity parity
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

**Proposed; NotRun.** 90/30 allocation cannot be duplicated by alternate method using same portion
