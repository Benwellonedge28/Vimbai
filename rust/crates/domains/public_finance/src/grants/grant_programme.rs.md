<!-- Grant programme qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for grant programme qualification.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

only named eligible programme and approved amounts qualify; no title matching

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Grant programme qualification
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

**Proposed; NotRun.** USD60/USD30 apply to two eligible programmes; USD10 remains unassigned
