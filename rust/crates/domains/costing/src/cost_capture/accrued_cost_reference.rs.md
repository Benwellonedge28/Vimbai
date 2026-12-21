# Ownership

This file owns accrued cost reference for costing.

Exact owner placement: `src/cost_capture/accrued_cost_reference.rs`, pinned master line 763.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 763 specifies src/cost_capture/accrued_cost_reference.rs.

Required behavior: Distinguish computed estimated accrual from authoritative Accounting-recognized expense.

Accept only scoped, versioned accrual evidence from its owner; references preserve effective period and never create posted accrual, payable or payment themselves.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
accrued cost reference for costing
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

File-specific proposed acceptance (NotRun): Reference approved unposted USD12 accrual on job J1. Demonstrate an equal amount with no matching J1 evidence cannot qualify, and original reference never increases posted totals.

Shared scoped acceptance context: [R](../../COSTING-ACCEPTANCE-149.md#r) (NotRun).

Original acceptance context: IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred. IC87-14 (NotRun): Amend freight cost after a cost period closes. Expected: Retain old snapshot and propose linked authorized correction; no silent revaluation of closed record.


---



### Revision 87: accrued cost reference for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 763.

Distinguish computed estimated accrual from authoritative Accounting-recognized expense.

Acceptance: IC87-09 (NotRun): Close month after known Inventory data, with related accounting outcome unknown. Expected: Operational valuation may qualify independently; no posted value or close qualification inferred. IC87-14 (NotRun): Amend freight cost after a cost period closes. Expected: Retain old snapshot and propose linked authorized correction; no silent revaluation of closed record.
