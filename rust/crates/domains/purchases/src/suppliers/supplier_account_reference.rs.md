<!-- Vendor account reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for vendor account reference.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

require own Book and owner of supplier reference, never copy liability via profile

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Vendor account reference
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

**Proposed; NotRun.** Hustle to Sole Trader preserves history; separate Company does not inherit
