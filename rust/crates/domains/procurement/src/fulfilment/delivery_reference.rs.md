<!-- Procurement delivery reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns supplier evidence link.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require scoped carrier, physical receipt and expected order versions as independent identities; joint identity isn't inferred from amount

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Procurement delivery reference contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PMX01 Order 12 pieces, supplier dispatches 10, 9 qualify and 1 is quarantined / Ordered 12, physically received 10, accepted 9, remaining authorized acceptance 3; preserve open discrepancy and no payable/payment from dispatch /; PMX16 Cutover imports equal order/lot counts but one original cost or supplier ID mislinks / Do not activate affected scope until immutable IDs and original transaction lineage reconcile /. Exercise the archived delivery reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
