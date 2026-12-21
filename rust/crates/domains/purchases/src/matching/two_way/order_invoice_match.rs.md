<!-- Order invoice comparison scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order invoice comparison scope.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

two-way agreement cannot qualify inspection or accepted quantity

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Order invoice comparison scope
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

**Proposed; NotRun.** USD25 invoice/order agreement still only22.50 supported after acceptance
