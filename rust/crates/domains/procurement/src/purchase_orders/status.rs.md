<!-- Order state projections; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order state projections.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

display reservation, acknowledgement and receipt scopes independently

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Order state projections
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

**Proposed; NotRun.** Approved+reserved does not render received or recognized
