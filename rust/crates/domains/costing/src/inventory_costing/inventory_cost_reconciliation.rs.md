# Ownership

This file owns inventory cost reconciliation for costing.

Exact owner placement: `src/inventory_costing/inventory_cost_reconciliation.rs`, pinned master line 1615.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1615 specifies src/inventory_costing/inventory_cost_reconciliation.rs.

Required behavior: Verify exact native layer scope and posting receipt status, never matching totals alone.

Reconcile exact lot, valuation basis, quantity and receipt identities as well as amounts, leaving discrepancies typed and non-posting.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
inventory cost reconciliation for costing
   ↓
authorized cost attribution or valuation consumer
```

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

File-specific proposed acceptance (NotRun): Match three eligible units on lot L2 for USD12 against a USD12 receipt for L3, and assert equal value fails reconciliation with the mismatched lot named.

Shared scoped acceptance context: [R](../../COSTING-ACCEPTANCE-149.md#r) (NotRun).

Original acceptance context: IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred. IC87-10 (NotRun): Migrate equal amounts with swapped lot, owner or historic receipt identities. Expected: Refuse activation despite totals; keep original source and staged mappings.


---



### Revision 87: inventory cost reconciliation for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1615.

Verify exact native layer scope and posting receipt status, never matching totals alone.

Acceptance: IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred. IC87-10 (NotRun): Migrate equal amounts with swapped lot, owner or historic receipt identities. Expected: Refuse activation despite totals; keep original source and staged mappings.
