# Ownership

This file owns model drift for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 707; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 707 specifies src/model_risk/model_drift.rs.

Required behavior: Detect changes in defined observed cohort only with comparable baseline and enough evidence.

Reconciliation rule: A supplied drift-assessment descriptor stores original model ID, exact edition and source-review cut separately from any new technical assessment or model change.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
model drift for Risk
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

Historical case `IR71-09` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1562; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy drift memo D1 references model edition 2 and cut C3, no replacement record; read D1/C3 and replacement absent.

IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct.


---



### Revision 71: Model Drift For Risk

**Planned; NotRun.** `src/model_risk/model_drift.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 707.

Detect changes in defined observed cohort only with comparable baseline and enough evidence.

Acceptance: IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct.
