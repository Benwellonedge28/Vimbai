<!-- Budget allocation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for budget allocation evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

freeze ordered recipient IDs and exact weight/amount attestations including unassigned remainder

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Budget allocation evidence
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

**Proposed; NotRun.** 100.01 splits33.34/33.34/33.33; zero driver unassigned
