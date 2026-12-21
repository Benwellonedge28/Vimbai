# Ownership

This file owns stress test comparison for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 767; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 767 specifies src/stress_testing/stress_test_comparison.rs.

Required behavior: Compare model output only at compatible scenario and cut; labels alone do not make horizons equivalent.

Reconciliation rule: A supplied comparison artifact preserves two hypothetical scenario editions and exact source result references independently from real outcomes.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
stress test comparison for Risk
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

File-specific proposed acceptance (NotRun): Toy comparison C1 refers to scenario S1 and S2 with results R1/R2; read both as simulated records and no observed outcome.

IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.


---



### Revision 71: Stress Test Comparison For Risk

**Planned; NotRun.** `src/stress_testing/stress_test_comparison.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 767.

Compare model output only at compatible scenario and cut; labels alone do not make horizons equivalent.

Acceptance: IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.
