# Ownership

This file owns direct cost capture for costing.

Exact owner placement: `src/cost_capture/direct_cost_capture.rs`, pinned master line 759.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 759 specifies src/cost_capture/direct_cost_capture.rs.

Required behavior: Record one exact attributable charge with material eligible source identity.

Bind an eligible direct source component to exactly one qualified cost object; no fallback to shared allocation for missing direct object or duplicate replay.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
direct cost capture for costing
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

File-specific proposed acceptance (NotRun): Capture USD18 against job J9 consuming source component S4. Replay once with same source and require one direct amount. Reassign S4 to J10 without separate corrective authority and retain J9 only.

Shared scoped acceptance context: [C](../../COSTING-ACCEPTANCE-149.md#c) (NotRun).

Original acceptance context: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.


---



### Revision 87: direct cost capture for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 759.

Record one exact attributable charge with material eligible source identity.

Acceptance: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.
