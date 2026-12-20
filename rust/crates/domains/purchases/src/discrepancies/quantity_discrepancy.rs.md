<!-- Purchases quantity discrepancy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns exact measured difference.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Keep order, received and eligible amounts separate, shortage/quarantine aren't zeros or automatically canceling remaining lines

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Purchases quantity discrepancy contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PMX01 Order 12 pieces, supplier dispatches 10, 9 qualify and 1 is quarantined / Ordered 12, physically received 10, accepted 9, remaining authorized acceptance 3; preserve open discrepancy and no payable/payment from dispatch /; PMX08 Machine reports 8 pieces complete but QC accepts 6 and holds 2 / 6 accepted and 2 held, receipt not inferred from completion, no release from exception /. Exercise the archived quantity discrepancy invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
