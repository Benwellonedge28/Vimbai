<!-- Purchases currency discrepancy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns unavailable quote handling.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Preserve native exact amounts and refuse comparison or allocation without accepted rate/unit/effective date

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Purchases currency discrepancy contract
   ↓
qualified operations, inventory or accounting consumers
~~~

# Scalability

No semantic limit is imposed on qualified lines, quantities or history. Use explicit resource budgets and no silent truncation

# Determinism

Pin stable identity, unit, policy, effective dates and ordering

# Resource safety

Use Safe Rust, checked arithmetic, bounded reads and scoped cancellation

# Errors

Distinguish incomplete, unknown, refused, stale revision and unauthorized

# Serialization

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): PMX14 Terms revised from USD to EUR without approved conversion for comparison / Keep native exact amounts and block qualified comparables, preserve previous quote revision /. Exercise the archived currency discrepancy invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
