# Ownership

This file owns recycling cost for costing.

Exact owner placement: `src/waste_costing/recycling_cost.rs`, pinned master line 1706.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1706 specifies src/waste_costing/recycling_cost.rs.

Required behavior: Keep approved recycling service and independently evidenced amount separate from revenue.

Recycling service cost and recovered value are separate scoped measures with evidence and version. No subtraction from cost is permitted before the recovery basis qualifies.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
recycling cost for costing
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

File-specific proposed acceptance (NotRun): Record two approved amounts: fee USD14 and unverified hypothetical recovery USD5. Return fee USD14 and estimate USD5 separately, not qualified net USD9.

Shared scoped acceptance context: [C](../../COSTING-ACCEPTANCE-149.md#c) (NotRun).

Original acceptance context: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.


---



### Revision 86: recycling cost for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1706.

Keep approved recycling service and independently evidenced amount separate from revenue.

Acceptance: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.
