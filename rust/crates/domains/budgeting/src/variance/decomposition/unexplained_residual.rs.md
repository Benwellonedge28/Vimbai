<!-- Residual variance coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for residual variance coverage.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

do not force incomplete decomposition to sum by synthetic adjustment; keep residual explicit

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Residual variance coverage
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

**Proposed; NotRun.** Absolute15 with no qualified decomposition remains unassigned, not zero percent
