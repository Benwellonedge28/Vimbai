<!-- Cross-entity budget cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cross-entity budget cuts.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

require both verified Book cuts and role mapping prior to consolidation; no merge by amount

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Cross-entity budget cuts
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

**Proposed; NotRun.** Foreign same total blocks qualified consolidation
