<!-- Settlement reference not execution; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for settlement reference not execution.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

permit scoped external evidence reference only; no fund transfer or automatic journal from an approval

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Settlement reference not execution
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

**Proposed; NotRun.** Approval without durable settlement/posting evidence stays independent
