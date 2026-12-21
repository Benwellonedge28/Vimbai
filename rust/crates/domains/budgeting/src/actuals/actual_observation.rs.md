<!-- Receipt observation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for receipt observation.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

recognize an observed receipt independently from certified amount; preserve source timestamp and owner lineage

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Receipt observation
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

**Proposed; NotRun.** USD20 unverified observation never increases 70 actual
