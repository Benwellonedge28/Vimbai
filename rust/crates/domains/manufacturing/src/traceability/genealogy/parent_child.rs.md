<!-- Manufacturing parent child contract; planned design only, no implementation claimed. -->

# Ownership

This file owns parent child for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Require valid predecessor/successor and distinguish rework from completely new output.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing parent child contract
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

**Proposed; NotRun.** MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. MC86-07 (NotRun): Recall a known defective input split across two lots with only one complete genealogy. Expected: List witnessed affected outputs and explicitly incomplete reachability; no false clean result. Module-specific check: parent child evidence preserves source edition and completeness; replay does not authorize a physical action.
