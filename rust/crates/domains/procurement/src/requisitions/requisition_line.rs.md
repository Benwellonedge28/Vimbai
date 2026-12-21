<!-- Requested quantity evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for requested quantity evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

record exact demand units and reason without an order or receipt

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Requested quantity evidence
   ↓
Administrative Procurement readers and qualification gate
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

**Proposed; NotRun.** Demand 12 approved, missing purchase authority yields no order
