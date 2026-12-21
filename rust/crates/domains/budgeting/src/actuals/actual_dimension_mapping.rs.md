<!-- Actual dimensions; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for actual dimensions.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

map exact account and department IDs separately rather than merging account keys

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Actual dimensions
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

**Proposed; NotRun.** Two department lines survive shared account and zero stays explicit
