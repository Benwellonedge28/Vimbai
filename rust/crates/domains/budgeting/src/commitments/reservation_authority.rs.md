<!-- Capacity and authority conjunction; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for capacity and authority conjunction.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

scoped authority may request hold but must not override transactional measured headroom

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Capacity and authority conjunction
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

**Proposed; NotRun.** Even when both actors authorized, concurrent 60/60 against100 yields at most one
