<!-- Partial acceptance accounting handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for partial acceptance accounting handoff.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

prepare no more than exact accepted amount and name held/disputed lines

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Partial acceptance accounting handoff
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

**Proposed; NotRun.** Accepted seven at2 gives14; six USD remains disputed
