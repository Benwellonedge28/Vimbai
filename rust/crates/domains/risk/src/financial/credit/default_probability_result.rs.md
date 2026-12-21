# Ownership

This file owns default probability result for Risk.

Exact repository placement verified against pinned master line 401; planned design only, not implementation evidence.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 401 specifies src/financial/credit/default_probability_result.rs.

Required behavior: Link classified horizon, implied probability and model version, not a guaranteed default outcome.

Reconciliation rule: Store externally produced model-result identity with classified horizon, version and evidence coverage; probability is an estimate not a confirmed future default.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
default probability result for Risk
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

File-specific proposed acceptance (NotRun): Synthetic results of 0.02 appear at 30-day and 365-day horizons; retain both descriptor horizons and reject direct comparison without comparable basis.

IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.


---



### Revision 71: Default Probability Result For Risk

**Planned; NotRun.** `src/financial/credit/default_probability_result.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 401.

Link classified horizon, implied probability and model version, not a guaranteed default outcome.

Acceptance: IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.
