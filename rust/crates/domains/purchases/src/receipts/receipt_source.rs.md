<!-- Receipt source basis; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for receipt source basis.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

tag offline transport evidence as distinct from inspected owner record

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Receipt source basis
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

**Proposed; NotRun.** Upload success does not classify as supplier accepted
