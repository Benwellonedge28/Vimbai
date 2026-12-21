# Ownership

This file owns disposal cost for costing.

Exact owner placement: `src/waste_costing/disposal_cost.rs`, pinned master line 1705.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1705 specifies src/waste_costing/disposal_cost.rs.

Required behavior: Record actual evidenced disposal charge and preserve planned versus witnessed results.

Accept only documented authorized service/disposition cost with matching waste lot and service interval; a scheduled disposal is not receipt evidence.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
disposal cost for costing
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

File-specific proposed acceptance (NotRun): Record approved completed service cost USD12 for lot W1. Offer USD12 estimate on another W2 appointment and keep it projected without upgrading disposition or recognition.

Shared scoped acceptance context: [C](../../COSTING-ACCEPTANCE-149.md#c) (NotRun).

Original acceptance context: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.


---



### Revision 86: disposal cost for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1705.

Record actual evidenced disposal charge and preserve planned versus witnessed results.

Acceptance: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.
