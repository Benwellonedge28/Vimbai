<!-- Manufacturing waste record contract; planned design only, no implementation claimed. -->

# Ownership

This file owns waste record for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Bind unique production waste fact, lot and measured native quantity independently of disposition.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing waste record contract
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

**Proposed; NotRun.** MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred. Separate proposed negative fixture, NotRun: A corrected quantity comes from a second recorded edition on the same lot: preserve both editions and avoid double-counting the observation.
