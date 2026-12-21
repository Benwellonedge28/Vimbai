<!-- Freight delivery linkage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for freight delivery linkage.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

preserve dispatched, accepted and unresolved unit evidence separately; no approval or posting inferred

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Freight delivery linkage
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

**Proposed; NotRun.** Ten dispatched/seven accepted at USD2 yields USD14 eligible, not20
