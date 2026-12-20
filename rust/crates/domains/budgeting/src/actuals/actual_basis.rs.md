<!-- Actual versus projected basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for actual versus projected basis.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

require posted or independently qualified actual basis; approved budget is comparator, not actual

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Actual versus projected basis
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

**Proposed; NotRun.** 100 approved distinct from70 actual and20 pending
