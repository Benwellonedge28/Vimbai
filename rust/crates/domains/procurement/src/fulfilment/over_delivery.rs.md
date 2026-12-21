<!-- Procurement over delivery contract; planned design only, no implementation claimed. -->

# Ownership

This file owns held receipt in excess of authority.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Open an exception; physical receipt proof can exist but no authority to accept excess or recognize money

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Procurement over delivery contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PMX01 Order 12 pieces, supplier dispatches 10, 9 qualify and 1 is quarantined / Ordered 12, physically received 10, accepted 9, remaining authorized acceptance 3; preserve open discrepancy and no payable/payment from dispatch /; PMX03 Supplier invoice USD 25 with USD 22.50 supported by qualified receipt / Proposed partial match USD 22.50, explicit USD 2.50 discrepancy; independent liability and allocation authorities /. Exercise the archived over delivery invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
