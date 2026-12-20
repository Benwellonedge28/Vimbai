<!-- Recurring service dates; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for recurring service dates.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

pin actual evidence dates separately from scheduled dates and buyer acceptance dates

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Recurring service dates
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

**Proposed; NotRun.** Three scheduled, two dated actual, one accepted
