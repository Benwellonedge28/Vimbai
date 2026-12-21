<!-- Process unit basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for process unit basis.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

source physical flow and equivalent units through distinct typed evidence channels

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Process unit basis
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

**Proposed; NotRun.** Validate 10 physical units while WIP quantity2 contributes only1 equivalent
