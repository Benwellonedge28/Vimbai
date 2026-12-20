<!-- Unapproved additional unit isolation; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for unapproved additional unit isolation.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

eligible accepted count may not exceed order revision; excess remains visible unqualified

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Unapproved additional unit isolation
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

**Proposed; NotRun.** Actual fixture12 ordered and10 received remains partial, not closed
