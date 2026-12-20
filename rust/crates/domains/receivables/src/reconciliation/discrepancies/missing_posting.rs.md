<!-- Report unverified Ledger effect; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed missing posting gap.

# Does not own

This file does not own Filling gap with duplicate journal.

# Invariants

Match exact receipt to current original owner lookup, not a matching total.

# Integration

~~~text
Expected accounting intent and owner result
   ↓
Report unverified Ledger effect
   ↓
Control report
~~~

# Scalability

Index open gaps.

# Determinism

Pin original operation.

# Resource safety

No posting from reporting.

# Errors

MissingReceipt.

# Serialization

Expected operation and last qualified state.

# Testing

**Proposed; NotRun.** Matching totals with missing journal proof still unresolved.
