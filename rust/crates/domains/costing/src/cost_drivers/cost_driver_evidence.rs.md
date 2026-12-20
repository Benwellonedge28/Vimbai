<!-- Driver basis verification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for driver basis verification.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

scope validated weights to owner, unit and recipient set; missing evidence differs from zero measured

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Driver basis verification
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

**Proposed; NotRun.** 3/1 qualified splits90/30; another method cannot copy proof independently
