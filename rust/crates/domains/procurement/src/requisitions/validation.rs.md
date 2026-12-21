<!-- Need versus order validation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for need versus order validation.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

evaluate need evidence and purchase authority as separate predicates

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Need versus order validation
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

**Proposed; NotRun.** Valid need12, unknown authority => approval recognized without order
