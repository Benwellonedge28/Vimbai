<!-- Manufacturing rolled throughput yield contract; planned design only, no implementation claimed. -->

# Ownership

This file owns rolled throughput yield for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Combine compatible verified stage cohorts and disclose missing denominator stage.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing rolled throughput yield contract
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

**Proposed; NotRun.** MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage. Module-specific check: rolled throughput yield evidence preserves source edition and completeness; replay does not authorize a physical action.
