# Ownership

This file owns normal capacity for costing.

Exact owner placement: `src/capacity_costing/normal_capacity.rs`, pinned master line 1500.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1500 specifies src/capacity_costing/normal_capacity.rs.

Required behavior: Bind approved period profile and evidence population used with exact basis.

Normal capacity carries an explicitly approved multi-period reference basis, not last observed usage or a fixed design limit.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
normal capacity for costing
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

File-specific proposed acceptance (NotRun): Owner approves 80 hours based on eight named historical intervals. A same-month actual of 60 must not swap in for the 80-hour normal denominator; remove the basis approval and withhold normalization.

Shared scoped acceptance context: [M](../../COSTING-ACCEPTANCE-149.md#m) (NotRun).

Original acceptance context: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.


---



### Revision 86: normal capacity for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1500.

Bind approved period profile and evidence population used with exact basis.

Acceptance: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.
