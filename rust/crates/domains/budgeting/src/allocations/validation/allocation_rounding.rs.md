<!-- Budget allocation rounding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for budget allocation rounding evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

apply only versioned exact precision and stable approved order for residual recipients

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Budget allocation rounding evidence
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

**Proposed; NotRun.** 100.01 at2dp gives larger cents to first two stable IDs
