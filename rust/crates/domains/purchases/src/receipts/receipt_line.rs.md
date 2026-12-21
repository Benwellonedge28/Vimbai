<!-- Quantity and hold partition; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for quantity and hold partition.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

one leg may have accepted and held portions with independent timestamps and exact quantity

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Quantity and hold partition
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

**Proposed; NotRun.** 12 order10 received,9 accepted,1 held remains three unaccepted
