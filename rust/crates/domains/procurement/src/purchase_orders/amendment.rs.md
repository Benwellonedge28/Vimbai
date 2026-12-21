<!-- Immutable order amendment; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for immutable order amendment.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

retain approved original and qualify successor under new price/supplier conditions

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Immutable order amendment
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

**Proposed; NotRun.** R1 authorization can't cross into amended quantity R2
