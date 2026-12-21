<!-- Scope-aware match context; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scope-aware match context.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

require same Book, supplier, currency, unit and operative receipts before numerical tolerance

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Scope-aware match context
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

**Proposed; NotRun.** USD25 different supplier still fails; correct scope supports22.50
