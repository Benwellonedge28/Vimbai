<!-- Institution consolidation boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for institution consolidation boundary.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

validate institution, reciprocal entity, period and currency before consolidating, not headline values

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Institution consolidation boundary
   ↓
Administrative Public_Finance readers and qualification gate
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

**Proposed; NotRun.** Same total but wrong loan counterparty blocks only affected elimination
