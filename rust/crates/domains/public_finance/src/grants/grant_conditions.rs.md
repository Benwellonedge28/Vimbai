<!-- Restriction edition continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for restriction edition continuity.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

pin grant conditions to exact edition throughout allocation; eligibility not determined from recipient name

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Restriction edition continuity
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

**Proposed; NotRun.** 60+30 allocated only to eligible programmes, residual10 retained
