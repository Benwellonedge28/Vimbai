# Ownership

This file owns idle capacity cost for costing.

Exact owner placement: `src/capacity_costing/idle_capacity_cost.rs`, pinned master line 1504.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1504 specifies src/capacity_costing/idle_capacity_cost.rs.

Required behavior: Use independent exact cost profile; do not allocate idle automatically to goods.

Idle cost is allocated only to a verified unused time span under the approved capacity and rate; a lack of usage telemetry is not proof of idle time.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
idle capacity cost for costing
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

File-specific proposed acceptance (NotRun): A qualified 10 unused hours at USD3/hour yields USD30 idle cost with no posting. Omit evidence for two of those hours and disclose incomplete coverage, not qualified USD30.

Shared scoped acceptance context: [F](../../COSTING-ACCEPTANCE-149.md#f) (NotRun).

Original acceptance context: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.


---



### Revision 86: idle capacity cost for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1504.

Use independent exact cost profile; do not allocate idle automatically to goods.

Acceptance: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. MC86-10 (NotRun): Compare fully covered zero denominator and missing actual capacity measure. Expected: Return Undefined for verified zero denominator and Incomplete for missing coverage.
