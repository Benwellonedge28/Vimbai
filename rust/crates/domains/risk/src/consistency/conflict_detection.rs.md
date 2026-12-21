# Ownership

This file owns conflict detection for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 1086; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 1086 specifies src/consistency/conflict_detection.rs.

Required behavior: Return precise conflict for expired limit or stale position. Retried changed digests do not reuse previous decisions.

Reconciliation rule: A record-view conflict descriptor preserves both supplied evidence versions instead of replacing one observation with another on arrival.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
conflict detection for Risk
   ↓
authorised risk, governance or reporting consumer
```

# Scalability

No semantic limit is imposed on qualified positions, transactions, observations or retained assessments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, valuation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, applicable horizon, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `IR71-12` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1565; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Two toy source records E1 edition 2 and E1 edition 3 have different status labels; display both versions and unresolved conflict, no policy decision.

IR71-12 (NotRun): Approved limit version changes and an older risk evaluation returns after a position revision changes. Expected: Reject old precondition for protected usage; record stale evaluation historically without treating it as current permission.


---



### Revision 71: Conflict Detection For Risk

**Planned; NotRun.** `src/consistency/conflict_detection.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 1086.

Return precise conflict for expired limit or stale position. Retried changed digests do not reuse previous decisions.

Acceptance: IR71-12 (NotRun): Approved limit version changes and an older risk evaluation returns after a position revision changes. Expected: Reject old precondition for protected usage; record stale evaluation historically without treating it as current permission.
