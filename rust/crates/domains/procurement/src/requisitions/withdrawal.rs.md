<!-- Demand withdrawal boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for demand withdrawal boundary.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

support a successor withdrawal only for unissued demand; retain prior decision and evidence

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Demand withdrawal boundary
   ↓
Administrative Procurement readers and qualification gate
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

**Proposed; NotRun.** With approved need12 and no order, withdrawal leaves historical approval and no effect
