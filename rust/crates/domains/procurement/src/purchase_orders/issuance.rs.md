<!-- Issued order boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for issued order boundary.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

require appropriate requested revision and independent authority; issuance never proves stock or posting

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Issued order boundary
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

**Proposed; NotRun.** Approved award + reservation with no stock receipt gives no stock/payable
