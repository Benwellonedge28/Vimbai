<!-- Exact reservation comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for exact reservation comparison.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

compare same-currency amounts to eligible headroom at original revision without approximation

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Exact reservation comparison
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

**Proposed; NotRun.** 60 admissible initially under100; further60 fails after first commits
