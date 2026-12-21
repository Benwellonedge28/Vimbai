<!-- Measured overhead reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for measured overhead reconciliation.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

separate budgeted numerator, verified measured activity and exact applied amount

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Measured overhead reconciliation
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

**Proposed; NotRun.** 84000/28000=3; 28000 observed gives84000; zero denominator undefined
