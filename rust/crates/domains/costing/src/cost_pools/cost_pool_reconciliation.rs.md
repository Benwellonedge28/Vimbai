<!-- Cost-pool cutover proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for cost-pool cutover proof.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

test exact source-to-job crosswalk alongside totals; retain old route on mismatch

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Cost-pool cutover proof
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

**Proposed; NotRun.** Equal sums with swapped source refs fail
