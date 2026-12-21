<!-- Rolling forecast snapshot evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for rolling forecast snapshot evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

publish point estimate, interval availability and pinned assumption graph separately

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Rolling forecast snapshot evidence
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

**Proposed; NotRun.** USD100 point with no confidence source leaves interval unavailable; cycle blocked
