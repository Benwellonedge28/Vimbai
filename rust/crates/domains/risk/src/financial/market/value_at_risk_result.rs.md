# Ownership

This file owns value at risk result for Risk.

Exact repository placement verified against pinned master line 427; planned design only, not implementation evidence.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 427 specifies src/financial/market/value_at_risk_result.rs.

Required behavior: Bind quantile method, horizon, confidence, currency and source window; loss estimate not maximum possible loss.

Reconciliation rule: Retain externally supplied result, quantile definition, window, confidence, currency and method version; estimated loss is not guaranteed maximum.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
value at risk result for Risk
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

File-specific proposed acceptance (NotRun): Two VaR descriptors show USD 100 with different confidence and window metadata. Preserve both and flag incomparable bases.

IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.


---



### Revision 71: Value At Risk Result For Risk

**Planned; NotRun.** `src/financial/market/value_at_risk_result.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 427.

Bind quantile method, horizon, confidence, currency and source window; loss estimate not maximum possible loss.

Acceptance: IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.
