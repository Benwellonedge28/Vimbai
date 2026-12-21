# Ownership

This file owns source event capture for costing.

Exact owner placement: `src/cost_capture/source_event_capture.rs`, pinned master line 764.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 764 specifies src/cost_capture/source_event_capture.rs.

Required behavior: Store immutable original event and scope; conflicting replay keeps both proof witnesses.

Accept only immutable owner event identity, revision and source cut; repeated transport delivery is not new economic activity.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
source event capture for costing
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

File-specific proposed acceptance (NotRun): Ingest event E1 revision R1 with eligible USD9 twice, expecting one stored source observation. Offer revised USD11 with no authorized successor link and refuse automatic replacement.

Shared scoped acceptance context: [C](../../COSTING-ACCEPTANCE-149.md#c) (NotRun).

Original acceptance context: IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.


---



### Revision 87: source event capture for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 764.

Store immutable original event and scope; conflicting replay keeps both proof witnesses.

Acceptance: IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.
