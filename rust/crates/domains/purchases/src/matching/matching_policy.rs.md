<!-- Tax and quality eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for tax and quality eligibility.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

version policy; missing tax basis remains unresolved even for inspected portion

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Tax and quality eligibility
   ↓
Administrative Purchases readers and qualification gate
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

**Proposed; NotRun.** Partial inspection with no tax policy never posts
