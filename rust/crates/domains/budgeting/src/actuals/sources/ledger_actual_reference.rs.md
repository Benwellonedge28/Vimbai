<!-- Durable ledger source reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for durable ledger source reference.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

require original owner receipt and typed leg lineage; proposal or request ID alone unqualified

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Durable ledger source reference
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

**Proposed; NotRun.** Commit receipt70 qualifies; unverified20 remains pending
