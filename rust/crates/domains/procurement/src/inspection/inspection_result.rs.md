<!-- Inspection decision receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for inspection decision receipt.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

only signed scoped inspection/acceptance evidence qualifies count; exact split required

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Inspection decision receipt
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

**Proposed; NotRun.** Inspection confirms 9 of received10 and holds1
