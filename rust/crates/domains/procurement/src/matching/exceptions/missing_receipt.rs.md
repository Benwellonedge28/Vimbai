<!-- Missing receipt exception; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for missing receipt exception.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

maintain unresolved flag through approved award and reservation, absence not zero nor complete

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Missing receipt exception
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

**Proposed; NotRun.** No stock receipt means no inventory or payable recognized
