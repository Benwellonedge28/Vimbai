<!-- Match versus liability disposition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for match versus liability disposition.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

expose billed, qualified, disputed and posted independently without payment execution

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Match versus liability disposition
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

**Proposed; NotRun.** USD100 billed,75 qualified liability,25 unresolved, posting unknown
