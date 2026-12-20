<!-- Historical actual period mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for historical actual period mapping.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

pin original fiscal definition and approval cut; future changes append only

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Historical actual period mapping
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

**Proposed; NotRun.** R2 plan edition cannot alter prior Accounting period view
