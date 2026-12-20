<!-- Approval versus posting stages; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for approval versus posting stages.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

register approved authority and independent durable posting status separately

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Approval versus posting stages
   ↓
Administrative Public_Finance readers and qualification gate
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

**Proposed; NotRun.** Approved appropriation but no posting receipt is unverified, not posted
