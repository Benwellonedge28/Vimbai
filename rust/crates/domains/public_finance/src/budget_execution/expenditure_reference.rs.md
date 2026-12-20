<!-- Applied expenditure evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for applied expenditure evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

link exact application to original commitment once, using independent owner outcome

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Applied expenditure evidence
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

**Proposed; NotRun.** Applying30 to70 leaves40 committed and30 spent
