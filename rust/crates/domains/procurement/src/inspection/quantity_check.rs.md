<!-- Inspection quantity proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for inspection quantity proof.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

keep checked quantity narrower than dispatch and accepted quantity separately

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Inspection quantity proof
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

**Proposed; NotRun.** Twelve ordered,10 received,9 accepted,1 held ->3 unaccepted
