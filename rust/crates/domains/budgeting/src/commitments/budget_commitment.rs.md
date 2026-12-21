<!-- Commitment lifecycle evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for commitment lifecycle evidence.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

authoritative budget records track committed/spent/available separately; no money movement

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Commitment lifecycle evidence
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

**Proposed; NotRun.** Approved100, committed70, settled-budget30 => committed40 spent30 available30
