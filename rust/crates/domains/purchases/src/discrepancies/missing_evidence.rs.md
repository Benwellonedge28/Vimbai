<!-- Missing Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable missing proof reason. The pinned owner design declares `src/discrepancies/missing_evidence.rs` at line 1417.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 62 source observation at 2187ba166dcc (blob 9245903a94f601e19ea06afa55f57912c470888b): Planned module named on line 1417 of the pinned master; no implementation at this path. Proposed qualified behavior: Report incomplete source safely, don't fabricate receipt or owner acceptance even where financial totals coincide.

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Missing Evidence
   ↓
qualified operations, inventory or accounting consumers
~~~

# Scalability

No semantic limit is imposed on qualified lines, quantities or history. Use explicit resource budgets and no silent truncation.

# Determinism

Pin stable identity, unit, policy, effective dates and ordering.

# Resource safety

Use Safe Rust, checked arithmetic, bounded reads and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused, stale revision and unauthorized.

# Serialization

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts.

# Testing

**Proposed; NotRun.** Given: Supplier invoice USD 25 with USD 22.50 supported by qualified receipt. Expected: Proposed partial match USD 22.50, explicit USD 2.50 discrepancy; independent liability and allocation authorities. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
