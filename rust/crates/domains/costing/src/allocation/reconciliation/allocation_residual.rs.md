<!-- Deterministic residual routing; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for deterministic residual routing.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

tie-break by stable recipient ID only under declared exact rounding convention

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Deterministic residual routing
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

**Proposed; NotRun.** 100.01 equal weights preserves ID order despite request permutation
