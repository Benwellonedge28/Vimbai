<!-- Procurement substitution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns controlled supplier replacement offer.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Different SKU/unit demands approved successor, criteria proof and compatible conversion, not a string alias or guessed ratio

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Procurement substitution contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PMX05 Supplier substitutes item with distinct SKU or unit ratio / Do not silently accept; verify new approved order/specification, supplier evidence and exact conversion before processing /. Exercise the archived substitution invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
