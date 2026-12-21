<!-- Manufacturing processing time contract; planned design only, no implementation claimed. -->

# Ownership

This file owns processing time for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Bind standards and verified actual measurements separately with explicit units.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing processing time contract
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

**Proposed; NotRun.** MC86-02 (NotRun): Reserve two machine hours twice against a three-hour qualified overlapping capacity window. Expected: At most one reservation commits; exact remaining one hour. MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. Separate proposed negative fixture, NotRun: Standard time is 30 minutes and independently recorded actual is 41 minutes: retain both values and neither overwrite nor activate plans.
