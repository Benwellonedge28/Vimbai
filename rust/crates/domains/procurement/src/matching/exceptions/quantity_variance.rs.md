<!-- Quantity discrepancy breakdown; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for quantity discrepancy breakdown.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

separately enumerate unreceived and held rather than collapsing both into shortage

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Quantity discrepancy breakdown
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

**Proposed; NotRun.** Three unaccepted = two not received + one held
