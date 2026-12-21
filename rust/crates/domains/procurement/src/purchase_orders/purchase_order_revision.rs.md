<!-- Revision-bound purchase approval; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for revision-bound purchase approval.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

material changes require distinct revision and fresh authorization

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Revision-bound purchase approval
   ↓
Administrative Procurement readers and qualification gate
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

**Proposed; NotRun.** Approval R1 for 12 at approved price cannot authorize changed R2
