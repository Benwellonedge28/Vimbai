# Ownership

This file owns capacity cost rate for costing.

Exact owner placement: `src/capacity_costing/capacity_cost_rate.rs`, pinned master line 1505.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1505 specifies src/capacity_costing/capacity_cost_rate.rs.

Required behavior: Divide compatible exact cost and qualified denominator; zero valid denominator Undefined, missing Incomplete.

Divide compatible eligible fixed cost by the explicitly approved capacity denominator using Common exact Money. A verified zero denominator is undefined, while absent denominator is incomplete.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
capacity cost rate for costing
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

File-specific proposed acceptance (NotRun): USD120 fixed and 40 eligible hours returns USD3/hour. Replace 40 with explicit zero and then omit it; require different undefined and incomplete outcomes.

Shared scoped acceptance context: [F](../../COSTING-ACCEPTANCE-149.md#f) (NotRun).

Original acceptance context: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.


---



### Revision 86: capacity cost rate for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1505.

Divide compatible exact cost and qualified denominator; zero valid denominator Undefined, missing Incomplete.

Acceptance: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.
