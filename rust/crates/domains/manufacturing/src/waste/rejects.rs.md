<!-- Manufacturing rejects contract; planned design only, no implementation claimed. -->

# Ownership

This file owns rejects for manufacturing.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Admit exact rejected subset without counting it twice on rework.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Manufacturing rejects contract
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

**Proposed; NotRun.** MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. Separate proposed negative fixture, NotRun: A replay repeats the same rejected line: retain first identity and original rejected count, with no inferred stock changes.
