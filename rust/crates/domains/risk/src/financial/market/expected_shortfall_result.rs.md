# Ownership

This file owns expected shortfall result for Risk.

Exact repository placement verified against pinned master line 428; planned design only, not implementation evidence.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 428 specifies src/financial/market/expected_shortfall_result.rs.

Required behavior: Keep exact tail estimator and observation count; sparse tail evidence remains explicitly qualified.

Reconciliation rule: Separate result estimator edition, tail observation count, confidence level and evidence coverage; unknown and sparse are not qualified equivalence.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
expected shortfall result for Risk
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

File-specific proposed acceptance (NotRun): Two external expected shortfall descriptors share amount USD 12; one uses a 20-observation history and one records unavailable tail-count evidence. Refuse direct comparison until basis qualifies.

IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.


---



### Revision 71: Expected Shortfall Result For Risk

**Planned; NotRun.** `src/financial/market/expected_shortfall_result.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 428.

Keep exact tail estimator and observation count; sparse tail evidence remains explicitly qualified.

Acceptance: IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.
