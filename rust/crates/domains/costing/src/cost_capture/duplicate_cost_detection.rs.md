# Ownership

This file owns duplicate cost detection for costing.

Exact owner placement: `src/cost_capture/duplicate_cost_detection.rs`, pinned master line 765.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 765 specifies src/cost_capture/duplicate_cost_detection.rs.

Required behavior: Use canonical source event roles and original scope to detect economic duplication across channels.

Deduplicate on original source identity and included component, not numeric amount or display label; preserve an explicit conflict for changed facts under the same identity.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
duplicate cost detection for costing
   ↓
authorized cost attribution or valuation consumer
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

File-specific proposed acceptance (NotRun): Consume two unique source components with exact USD20 each and admit both once. Replay first component unchanged and total stays USD40; change its amount under same identity and reject conflicting reuse.

Shared scoped acceptance context: [C](../../COSTING-ACCEPTANCE-149.md#c) (NotRun).

Original acceptance context: IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.


---



### Revision 87: duplicate cost detection for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 765.

Use canonical source event roles and original scope to detect economic duplication across channels.

Acceptance: IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.
