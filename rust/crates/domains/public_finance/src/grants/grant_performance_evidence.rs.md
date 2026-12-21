<!-- Observed grant performance; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for observed grant performance.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

aggregate only qualified delivery observations, disclosing coverage without identifying individuals

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Observed grant performance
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

**Proposed; NotRun.** Plan100 and qualified73 shows observed73 and gap
