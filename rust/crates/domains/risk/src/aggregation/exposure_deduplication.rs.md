# Ownership

This file owns exposure deduplication for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 729; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 729 specifies src/aggregation/exposure_deduplication.rs.

Required behavior: Resolve overlapping underlying exposures by canonical qualified event, maintaining independent gross and allocated views.

Reconciliation rule: Record-coverage deduplication keeps distinct supplied source IDs separate despite equal human-readable labels, preserving original references and reporting exact coverage.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
exposure deduplication for Risk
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

Historical case `IR71-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1564; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy register expects evidence IDs A and B and receives A twice plus B; read coverage A and B once each and retain one replay observation.

IR71-11 (NotRun): Two individually risky positions overlap by underlying exposure and their covariance source is missing. Expected: Preserve gross exposure, do not claim diversification benefit or double count same held interest.


---



### Revision 71: Exposure Deduplication For Risk

**Planned; NotRun.** `src/aggregation/exposure_deduplication.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 729.

Resolve overlapping underlying exposures by canonical qualified event, maintaining independent gross and allocated views.

Acceptance: IR71-11 (NotRun): Two individually risky positions overlap by underlying exposure and their covariance source is missing. Expected: Preserve gross exposure, do not claim diversification benefit or double count same held interest.
