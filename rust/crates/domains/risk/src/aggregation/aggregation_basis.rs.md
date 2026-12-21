# Ownership

This file owns aggregation basis for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 728; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 728 specifies src/aggregation/aggregation_basis.rs.

Required behavior: Require declared metric and horizon, cut and units before compatible aggregation.

Reconciliation rule: Aggregation metadata preserves supplied basis-document edition, exact unit and source cut separately from the result reference, without calculating a risk measure.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
aggregation basis for Risk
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

Historical case `IR71-10` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1563; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock basis B1 references source cut C2 and unit U1; report R1 refers to B1, keep all three references without producing a numerical result.

IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.


---



### Revision 71: Aggregation Basis For Risk

**Planned; NotRun.** `src/aggregation/aggregation_basis.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 728.

Require declared metric and horizon, cut and units before compatible aggregation.

Acceptance: IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.
