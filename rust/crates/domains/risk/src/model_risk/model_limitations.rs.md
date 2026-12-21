# Ownership

This file owns model limitations for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 703; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 703 specifies src/model_risk/model_limitations.rs.

Required behavior: Surface missing inputs, methodology limits and unsupported outcomes; do not hide limitations after export.

Reconciliation rule: The limitations record retains supplied memorandum reference, revision and linked model identity without inferring reliability or changing model behavior.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
model limitations for Risk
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

File-specific proposed acceptance (NotRun): Mock model M2 has limitation memo L1 version 3; changing its title does not alter the stored L1/M2 link.

IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct.


---



### Revision 71: Model Limitations For Risk

**Planned; NotRun.** `src/model_risk/model_limitations.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 703.

Surface missing inputs, methodology limits and unsupported outcomes; do not hide limitations after export.

Acceptance: IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct.
