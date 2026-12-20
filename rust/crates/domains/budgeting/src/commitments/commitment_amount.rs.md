<!-- Exact unconsumed commitment; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact unconsumed commitment.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

compute remaining committed amount after an independently qualified authorized liquidation

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Exact unconsumed commitment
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

**Proposed; NotRun.** Initial70 drawn down30 gives40 left, not an additional allocation of30
