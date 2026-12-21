<!-- Price component exactness; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for price component exactness.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

isolate quantity times actual-standard price under pinned convention, no usage component

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Price component exactness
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

**Proposed; NotRun.** Seven units at actual12 and standard10 =>14 adverse
