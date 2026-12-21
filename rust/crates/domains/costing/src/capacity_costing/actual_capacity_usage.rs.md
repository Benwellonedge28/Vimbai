# Ownership

This file owns actual capacity usage for costing.

Exact owner placement: `src/capacity_costing/actual_capacity_usage.rs`, pinned master line 1502.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1502 specifies src/capacity_costing/actual_capacity_usage.rs.

Required behavior: Qualify independently verified usage and missing coverage, not planned setup durations.

Qualify measured occupied intervals independently of plans and do not spend the same machine-hour twice when duplicate witnesses refer to one interval.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
actual capacity usage for costing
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

File-specific proposed acceptance (NotRun): Two observers attest the same two-hour use on a machine; report actual two hours with both witnesses. Remove the interval source and refuse complete coverage rather than report zero.

Shared scoped acceptance context: [M](../../COSTING-ACCEPTANCE-149.md#m) (NotRun).

Original acceptance context: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.


---



### Revision 86: actual capacity usage for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1502.

Qualify independently verified usage and missing coverage, not planned setup durations.

Acceptance: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.
