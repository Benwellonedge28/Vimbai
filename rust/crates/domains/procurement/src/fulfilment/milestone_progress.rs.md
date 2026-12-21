<!-- Procurement milestone progress contract; planned design only, no implementation claimed. -->

# Ownership

This file owns service/works output progress reports.

# Does not own

This file does not own independent stock, financial or external effects outside this lane; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Bind inspected milestones and authentic completion proof, separate from supplier statement and invoice lifecycle

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Procurement milestone progress contract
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): PMX03 Supplier invoice USD 25 with USD 22.50 supported by qualified receipt / Proposed partial match USD 22.50, explicit USD 2.50 discrepancy; independent liability and allocation authorities /; PMX08 Machine reports 8 pieces complete but QC accepts 6 and holds 2 / 6 accepted and 2 held, receipt not inferred from completion, no release from exception /. Exercise the archived milestone progress invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
