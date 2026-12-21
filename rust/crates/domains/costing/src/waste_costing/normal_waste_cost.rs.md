# Ownership

This file owns normal waste cost for costing.

Exact owner placement: `src/waste_costing/normal_waste_cost.rs`, pinned master line 1701.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1701 specifies src/waste_costing/normal_waste_cost.rs.

Required behavior: Bind approved normal-loss policy and distinguish expected versus observed losses.

A normal waste costing basis refers to an approved yield convention and verified quantity for the production run; an unobserved loss is not assumed to meet normal threshold.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
normal waste cost for costing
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

File-specific proposed acceptance (NotRun): Approved normal threshold 2 units, observed qualified waste 1 unit at USD3. Classify USD3 separately; omit verified observation and do not infer normal USD6 from the threshold.

Shared scoped acceptance context: [J](../../COSTING-ACCEPTANCE-149.md#j) (NotRun).

Original acceptance context: MC86-08 (NotRun): Process USD 60 beginning WIP plus USD 140 qualified new costs, with USD 150 transferred and USD 50 remaining. Expected: Conserve exact 200 and keep accepted output/Inventory/Accounting states separate. MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.


---



### Revision 86: normal waste cost for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1701.

Bind approved normal-loss policy and distinguish expected versus observed losses.

Acceptance: MC86-08 (NotRun): Process USD 60 beginning WIP plus USD 140 qualified new costs, with USD 150 transferred and USD 50 remaining. Expected: Conserve exact 200 and keep accepted output/Inventory/Accounting states separate. MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.
