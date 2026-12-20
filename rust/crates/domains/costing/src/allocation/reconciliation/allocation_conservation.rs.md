<!-- Allocation conservation proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for allocation conservation proof.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

assert exact allocated plus residual equals source pool in same currency; no fictitious recipients

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Allocation conservation proof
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

**Proposed; NotRun.** 100.01 resolves33.34/33.34/33.33 with zero remainder
