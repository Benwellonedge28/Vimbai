<!-- Demand split conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for demand split conservation.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

child demand quantities conserve source line and retain origin, cannot multiply approval

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Demand split conservation
   ↓
Administrative Procurement readers and qualification gate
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

**Proposed; NotRun.** Split 12 into7 and5; absent qualified purchasing authority neither creates order
