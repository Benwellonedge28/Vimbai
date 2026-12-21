# Ownership

This file owns practical capacity for costing.

Exact owner placement: `src/capacity_costing/practical_capacity.rs`, pinned master line 1499.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1499 specifies src/capacity_costing/practical_capacity.rs.

Required behavior: Deduct unique evidenced planned unavailability and maintain scope gaps.

Subtract only independently accepted planned-unavailable intervals from theoretical capacity, deduplicating overlapping intervals using resource identity and timestamps.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
practical capacity for costing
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

File-specific proposed acceptance (NotRun): From 40 hours subtract downtime 09:00–11:00 and a duplicate schedule 10:00–12:00 on one day, yielding 37 hours. Replay either witness and verify deduction remains three hours.

Shared scoped acceptance context: [M](../../COSTING-ACCEPTANCE-149.md#m) (NotRun).

Original acceptance context: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction.


---



### Revision 86: practical capacity for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1499.

Deduct unique evidenced planned unavailability and maintain scope gaps.

Acceptance: MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction.
