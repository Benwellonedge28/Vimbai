<!-- Scoped service candidate; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped service candidate.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

verify service owner receipt and authoritative code before reconciliation or posting classification

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Scoped service candidate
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

**Proposed; NotRun.** Equal USD with unrelated job ref does not qualify
