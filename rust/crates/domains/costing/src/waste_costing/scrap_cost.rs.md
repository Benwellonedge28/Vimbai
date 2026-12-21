# Ownership

This file owns scrap cost for costing.

Exact owner placement: `src/waste_costing/scrap_cost.rs`, pinned master line 1703.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1703 specifies src/waste_costing/scrap_cost.rs.

Required behavior: Identify exact admitted scrap cost, distinct from provisional recovery or stock value.

Distinguish scrap valuation reference from verified custody removal and realized recovery, retaining original verified amounts if scope becomes incomplete.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
scrap cost for costing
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

File-specific proposed acceptance (NotRun): Inventory owner reports 2 scrap items at USD3 each with no recovery. Output USD6 cost basis and no cash effect; change receipt to different lot and withdraw qualification for the scrap record.

Shared scoped acceptance context: [J](../../COSTING-ACCEPTANCE-149.md#j) (NotRun).

Original acceptance context: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.


---



### Revision 86: scrap cost for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1703.

Identify exact admitted scrap cost, distinct from provisional recovery or stock value.

Acceptance: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.
