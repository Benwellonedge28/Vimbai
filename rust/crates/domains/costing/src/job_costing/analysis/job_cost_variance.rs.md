<!-- Late job variance comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for late job variance comparison.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

compare immutable closed-job cost and independently authorized successor under same scope

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Late job variance comparison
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

**Proposed; NotRun.** Closed60 plus qualified late15 => successor75, prior60 not rewritten
