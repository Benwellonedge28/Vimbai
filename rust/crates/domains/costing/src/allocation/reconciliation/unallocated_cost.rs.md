<!-- Unassigned cost evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for unassigned cost evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

explicitly keep whole pool unassigned on zero denominator; no assumed equal weights

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Unassigned cost evidence
   ↓
Administrative Costing readers and qualification gate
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

**Proposed; NotRun.** USD100.01 stays unassigned and UndefinedBasis
