# Ownership

This file owns spoilage cost for costing.

Exact owner placement: `src/waste_costing/spoilage_cost.rs`, pinned master line 1704.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1704 specifies src/waste_costing/spoilage_cost.rs.

Required behavior: Bind stage-specific confirmed spoilage quantity and scope; no inferred disposal authority.

Keep supplied spoilage count and eligible monetary unit basis tied to source lot, without estimating physical cause or modifying inventory counts.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
spoilage cost for costing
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

File-specific proposed acceptance (NotRun): Two verified spoilage units at USD7 produce USD14 candidate cost. Add same USD14 for a different batch and do not replace original batch or trigger posting.

Shared scoped acceptance context: [J](../../COSTING-ACCEPTANCE-149.md#j) (NotRun).

Original acceptance context: MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.


---



### Revision 86: spoilage cost for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1704.

Bind stage-specific confirmed spoilage quantity and scope; no inferred disposal authority.

Acceptance: MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred.
