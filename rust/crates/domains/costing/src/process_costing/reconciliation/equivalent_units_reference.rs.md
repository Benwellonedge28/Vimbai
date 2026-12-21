<!-- Equivalent units owner reference; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for equivalent units owner reference.

# Does not own

This file does not own payment execution, ledger posting, changing source evidence or owner authority.

# Invariants

qualify exact completion ratio and WIP scope without inventory mutation

# Integration

~~~text
Scoped source evidence owner and approved configuration
   ↓
Equivalent units owner reference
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

**Proposed; NotRun.** 2 WIP at 50% yield1 equivalent unit and still 2 physical WIP
