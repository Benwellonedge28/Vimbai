<!-- Owner-qualified liquidation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for owner-qualified liquidation evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

apply spent increase and commitment decrease atomically from same reservation and original receipt

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Owner-qualified liquidation evidence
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

**Proposed; NotRun.** Applied30 moves committed70→40 and spent0→30, with unchanged availability30
