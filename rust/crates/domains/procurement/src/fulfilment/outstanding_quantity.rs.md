<!-- Procurement outstanding quantity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns exact unused order capacity.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Compute approved order less accepted including authorized adjustments; don't zero future work when one line is done

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Procurement outstanding quantity contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PMX01 Order 12 pieces, supplier dispatches 10, 9 qualify and 1 is quarantined / Ordered 12, physically received 10, accepted 9, remaining authorized acceptance 3; preserve open discrepancy and no payable/payment from dispatch /; PMX12 Returns approved for 3 but vendor receipt confirms 2 / 2 externally accepted, 1 outstanding; credit, posting and refund separate /. Exercise the archived outstanding quantity invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
