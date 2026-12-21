<!-- Receipt replay identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for receipt replay identity.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

bind receipt source and exact payload; same operation cannot increase quantity twice

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Receipt replay identity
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

**Proposed; NotRun.** Replaying warehouse receipt keeps received10 accepted9
