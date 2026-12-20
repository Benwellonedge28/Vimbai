<!-- Manufacturing reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Compare measured losses, disposal, confirmed recovered portion and exact qualified costing link.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing reconciliation contract
   ↓
authorized Manufacturing, Inventory or Costing consumer
~~~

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

**Proposed; NotRun.** MC86-08 (NotRun): Process USD 60 beginning WIP plus USD 140 qualified new costs, with USD 150 transferred and USD 50 remaining. Expected: Conserve exact 200 and keep accepted output/Inventory/Accounting states separate. MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred. Separate proposed negative fixture, NotRun: The original waste record equals the summary numerically but the lot identity differs: block reconciliation until exact same-owner lot evidence matches.
