# Ownership

This file owns cost capture validation for costing.

Exact owner placement: `src/cost_capture/cost_capture_validation.rs`, pinned master line 766.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 766 specifies src/cost_capture/cost_capture_validation.rs.

Required behavior: Report missing required charges and reject malformed native amounts instead of defaulting zero.

Validate source type, scope, effective interval, coverage and precision before admitting the cost candidate; numeric compatibility alone does not confer approval.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
cost capture validation for costing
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

File-specific proposed acceptance (NotRun): Supply USD12 candidate with authorized event for job A, then identical amount and date under job B evidence; refuse B with no new Costing result or ledger posting.

Shared scoped acceptance context: [R](../../COSTING-ACCEPTANCE-149.md#r) (NotRun).

Original acceptance context: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-11 (NotRun): Pass a complete measured zero cost and then omit cost evidence entirely. Expected: Return known zero versus incomplete cost distinctly.


---



### Revision 87: cost capture validation for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 766.

Report missing required charges and reject malformed native amounts instead of defaulting zero.

Acceptance: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-11 (NotRun): Pass a complete measured zero cost and then omit cost evidence entirely. Expected: Return known zero versus incomplete cost distinctly.
