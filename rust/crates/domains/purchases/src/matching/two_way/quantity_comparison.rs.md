<!-- Order-to-bill quantity distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order-to-bill quantity distinction.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

quantity compared in exact units without substituting inspection outcome

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Order-to-bill quantity distinction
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

**Proposed; NotRun.** 12 ordered,10 received cannot represent ten accepted
