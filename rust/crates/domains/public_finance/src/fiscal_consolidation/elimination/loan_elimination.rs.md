<!-- Advisory loan elimination; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for advisory loan elimination.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

produce group-only qualified projection; source loan records remain unchanged and unresolved sides never net

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Advisory loan elimination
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

**Proposed; NotRun.** Same totals and wrong party blocks loan elimination and both books untouched
