<!-- Absolute variance typed result; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for absolute variance typed result.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

exact actual-minus-budget using qualified comparable Money; do not infer favorable outcome from sign alone

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Absolute variance typed result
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

**Proposed; NotRun.** Budget0/actual15 yields absolute15
