<!-- Execution scope before equality; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for execution scope before equality.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

compare exact Book and original source before certifying target equality; keep prior reader on mismatch

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Execution scope before equality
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

**Proposed; NotRun.** Equal projections with wrong Book cannot cut over
