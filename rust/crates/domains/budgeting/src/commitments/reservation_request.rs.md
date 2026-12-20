<!-- Reservation command identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for reservation command identity.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

bind original operation digest to exact expected revision and scoped request amount

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Reservation command identity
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

**Proposed; NotRun.** Two commands of60 for100 cannot both succeed
