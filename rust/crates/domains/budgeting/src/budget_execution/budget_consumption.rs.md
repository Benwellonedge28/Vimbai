<!-- Availability preservation under reclassification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for availability preservation under reclassification.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

reclassify from commitment to spent, without adding new consumption

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Availability preservation under reclassification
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

**Proposed; NotRun.** USD30 moves between committed and spent with availability unchanged at30
