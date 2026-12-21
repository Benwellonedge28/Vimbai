# Ownership

This file owns budgeted capacity for costing.

Exact owner placement: `src/capacity_costing/budgeted_capacity.rs`, pinned master line 1501.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1501 specifies src/capacity_costing/budgeted_capacity.rs.

Required behavior: Observe Budgeting-approved estimate distinct from actual period utilization.

A budgeted capacity profile is a planning ceiling for named resources and periods, not an actual usage report or an operational authorization.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
budgeted capacity for costing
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

File-specific proposed acceptance (NotRun): On approved capacity 40 hours per week, accept a 32-hour prospective budget with its plan reference. Poll the actual view and verify it remains unknown until separate measurement arrives.

Shared scoped acceptance context: [M](../../COSTING-ACCEPTANCE-149.md#m) (NotRun).

Original acceptance context: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction.


---



### Revision 86: budgeted capacity for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1501.

Observe Budgeting-approved estimate distinct from actual period utilization.

Acceptance: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction.
