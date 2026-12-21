# Ownership

This file owns independent validation for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 705; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 705 specifies src/model_risk/independent_validation.rs.

Required behavior: Require actual independent reviewer authority and conflict resolution. Internal acceptance is not independent validation.

Reconciliation rule: An independent review descriptor records supplied reviewer document and source-model version separately from internal observations.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
independent validation for Risk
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

Historical case `IR71-14` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1567; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy record I1 links independent review memorandum V2 for model edition M3, with no matching internal review; read V2/M3 and internal review absent.

IR71-14 (NotRun): Control owner proposes mitigation and labels risk closed, but independent evidence is absent. Expected: Keep treatment/proposed closure separate from verified control effectiveness and formal risk acceptance.


---



### Revision 71: Independent Validation For Risk

**Planned; NotRun.** `src/model_risk/independent_validation.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 705.

Require actual independent reviewer authority and conflict resolution. Internal acceptance is not independent validation.

Acceptance: IR71-14 (NotRun): Control owner proposes mitigation and labels risk closed, but independent evidence is absent. Expected: Keep treatment/proposed closure separate from verified control effectiveness and formal risk acceptance.
