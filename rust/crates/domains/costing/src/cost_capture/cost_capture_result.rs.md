# Ownership

This file owns cost capture result for costing.

Exact owner placement: `src/cost_capture/cost_capture_result.rs`, pinned master line 758.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 758 specifies src/cost_capture/cost_capture_result.rs.

Required behavior: Return admitted, conflict, estimated and incomplete figures separately.

Separate prior confirmed capture, new confirmed capture, and incomplete owner-evidence states even when visible amount is identical.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
cost capture result for costing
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

File-specific proposed acceptance (NotRun): Send synthetic USD20 original and then exact replay; inspect distinct new/replayed status with one receipt. Present USD20 from partial external evidence and return incomplete with no ledger effect.

Shared scoped acceptance context: [C](../../COSTING-ACCEPTANCE-149.md#c) (NotRun).

Original acceptance context: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-11 (NotRun): Pass a complete measured zero cost and then omit cost evidence entirely. Expected: Return known zero versus incomplete cost distinctly.


---



### Revision 87: cost capture result for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 758.

Return admitted, conflict, estimated and incomplete figures separately.

Acceptance: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-11 (NotRun): Pass a complete measured zero cost and then omit cost evidence entirely. Expected: Return known zero versus incomplete cost distinctly.
