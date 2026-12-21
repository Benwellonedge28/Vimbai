# Ownership

This file owns model reference for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 699; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 699 specifies src/model_risk/model_reference.rs.

Required behavior: Identify approved model/version and qualified intended use without executing replacement model implicitly.

Reconciliation rule: Retain supplied model record identity and version independently from reported result provenance or any reviewed use decision; no model execution.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
model reference for Risk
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

File-specific proposed acceptance (NotRun): Toy administrative model reference M1 version 2 points to fictional dataset cut C1; selected record remains M1 version 2 even after M2 appears.

IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct.


---



### Revision 71: Model Reference For Risk

**Planned; NotRun.** `src/model_risk/model_reference.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 699.

Identify approved model/version and qualified intended use without executing replacement model implicitly.

Acceptance: IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct.
