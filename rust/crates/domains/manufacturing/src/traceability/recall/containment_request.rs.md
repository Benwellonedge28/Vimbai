<!-- Manufacturing containment request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns containment request for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Record authorized intent to qualified Inventory owner, not completed containment.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing containment request contract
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

**Proposed; NotRun.** MC86-07 (NotRun): Recall a known defective input split across two lots with only one complete genealogy. Expected: List witnessed affected outputs and explicitly incomplete reachability; no false clean result. MC86-15 (NotRun): Change acceptance evidence so a previously accepted lot is later disputed. Expected: Append hold and correction immediately at current authority; retain original receipt and independently qualify reversal. Module-specific check: containment request evidence preserves source edition and completeness; replay does not authorize a physical action.
