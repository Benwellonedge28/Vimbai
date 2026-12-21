<!-- Scoped pool lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped pool lineage.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

bind allocation request to original qualified source money and exact driver revision

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Scoped pool lineage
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

**Proposed; NotRun.** Zero-driver pool100.01 remains entirely unassigned
