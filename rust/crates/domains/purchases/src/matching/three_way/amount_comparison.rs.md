<!-- Exact matched amount determination; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact matched amount determination.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

calculate exact known eligible sub-total, reject cross-currency or incompatible unit

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Exact matched amount determination
   ↓
Administrative Purchases readers and qualification gate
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

**Proposed; NotRun.** USD22.50 eligible vs25 claimed, gap2.50
