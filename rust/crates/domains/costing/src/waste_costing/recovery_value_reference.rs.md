# Ownership

This file owns recovery value reference for costing.

Exact owner placement: `src/waste_costing/recovery_value_reference.rs`, pinned master line 1707.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1707 specifies src/waste_costing/recovery_value_reference.rs.

Required behavior: Require qualified evidence for actual recovery; estimate is not funds or inventory.

Keep candidate recovery value, verified realization and ledger recognition as independently qualified records; equal amounts do not establish reference matching.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
recovery value reference for costing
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

File-specific proposed acceptance (NotRun): A hypothetical scrap estimate USD12 has no owner recovery proof, so show estimated USD12 and no realized recovery. An equal amount from W2 cannot settle W1.

Shared scoped acceptance context: [R](../../COSTING-ACCEPTANCE-149.md#r) (NotRun).

Original acceptance context: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.


---



### Revision 86: recovery value reference for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1707.

Require qualified evidence for actual recovery; estimate is not funds or inventory.

Acceptance: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.
