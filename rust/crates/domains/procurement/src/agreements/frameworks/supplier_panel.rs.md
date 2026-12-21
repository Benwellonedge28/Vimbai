<!-- Supplier panel qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for supplier panel qualification.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

restrict eligible choices to original approved panel; supplier approval is not available capacity

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Supplier panel qualification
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

**Proposed; NotRun.** Two eligible calloffs8 cannot both consume authorized ceiling12
