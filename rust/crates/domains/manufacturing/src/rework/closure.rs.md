<!-- Manufacturing closure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns closure for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Require qualified disposition for all reworked units and independent stock/cost evidence where applicable.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing closure contract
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

**Proposed; NotRun.** MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. MC86-15 (NotRun): Change acceptance evidence so a previously accepted lot is later disputed. Expected: Append hold and correction immediately at current authority; retain original receipt and independently qualify reversal. Separate proposed negative fixture, NotRun: All successor units have independent quality decisions but one required stock receipt is absent: retain unresolved stock evidence and do not mark complete.
