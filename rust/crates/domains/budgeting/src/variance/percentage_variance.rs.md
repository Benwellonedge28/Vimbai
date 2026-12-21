<!-- Zero-budget ratio semantics; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for zero-budget ratio semantics.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

undefined for explicit zero denominator; missing input separately incomplete, not zero

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Zero-budget ratio semantics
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

**Proposed; NotRun.** Actual15/budget0 yields no ratio, absolute15 unaffected
