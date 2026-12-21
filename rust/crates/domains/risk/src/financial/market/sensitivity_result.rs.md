# Ownership

This file owns sensitivity result for Risk.

Exact repository placement verified against pinned master line 426; planned design only, not implementation evidence.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 426 specifies src/financial/market/sensitivity_result.rs.

Required behavior: Record bump, units, underlying base run and method version to reproduce sensitivity.

Reconciliation rule: Preserve supplied perturbation size, units, base-run provenance and method edition; do not infer comparable scenario results from equal display magnitudes.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
sensitivity result for Risk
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

File-specific proposed acceptance (NotRun): Two result descriptors display 5 but one is USD per percentage point and the other USD per unit. Keep both typed basis and refuse direct aggregation.

IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.


---



### Revision 71: Sensitivity Result For Risk

**Planned; NotRun.** `src/financial/market/sensitivity_result.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 426.

Record bump, units, underlying base run and method version to reproduce sensitivity.

Acceptance: IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.
