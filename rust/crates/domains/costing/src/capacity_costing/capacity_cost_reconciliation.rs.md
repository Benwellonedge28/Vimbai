# Ownership

This file owns capacity cost reconciliation for costing.

Exact owner placement: `src/capacity_costing/capacity_cost_reconciliation.rs`, pinned master line 1506.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1506 specifies src/capacity_costing/capacity_cost_reconciliation.rs.

Required behavior: Reconcile used and idle components to named pool without counting downtime twice.

Tie fixed pool, chargeable usage and idle amount to the same resource/cut and independently verify the split before marking reconciled.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
capacity cost reconciliation for costing
   ↓
authorized costing, reporting or Accounting consumer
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

File-specific proposed acceptance (NotRun): Use USD120 pool, 40 hours, and verified 30 used. Report USD90 used and USD30 idle from same scope. Change used time to another resource with equal hours and withhold reconciliation.

Shared scoped acceptance context: [M](../../COSTING-ACCEPTANCE-149.md#m) (NotRun).

Original acceptance context: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-08 (NotRun): Process USD 60 beginning WIP plus USD 140 qualified new costs, with USD 150 transferred and USD 50 remaining. Expected: Conserve exact 200 and keep accepted output/Inventory/Accounting states separate.


---



### Revision 86: capacity cost reconciliation for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1506.

Reconcile used and idle components to named pool without counting downtime twice.

Acceptance: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-08 (NotRun): Process USD 60 beginning WIP plus USD 140 qualified new costs, with USD 150 transferred and USD 50 remaining. Expected: Conserve exact 200 and keep accepted output/Inventory/Accounting states separate.
