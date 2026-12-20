<!-- Job source evidence matching; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for job source evidence matching.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

unique source references and job ownership must align independently of money and owner commit

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Job source evidence matching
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

**Proposed; NotRun.** Equal amounts from distinct jobs do not reconcile; missing receipt unposted
