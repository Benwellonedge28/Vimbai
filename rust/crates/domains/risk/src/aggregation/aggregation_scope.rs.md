# Ownership

This file owns aggregation scope for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 727; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 727 specifies src/aggregation/aggregation_scope.rs.

Required behavior: Check each allowed member scope and report gaps without exposing unrelated account identity.

Reconciliation rule: An aggregation descriptor retains original scoped source-document IDs and versioned membership records; similarly named subjects cannot be merged implicitly.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
aggregation scope for Risk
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

Historical case `IR71-16` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1569; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy administrative segments P1 and P2 share name Office and distinct IDs; read both as separate scope descriptor members.

IR71-16 (NotRun): A risk viewer requests one Book’s aggregate while another Book's protected holdings exist. Expected: Exclude unauthorized positions, explanations and source identifiers; log only allowed scoped evidence.


---



### Revision 71: Aggregation Scope For Risk

**Planned; NotRun.** `src/aggregation/aggregation_scope.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 727.

Check each allowed member scope and report gaps without exposing unrelated account identity.

Acceptance: IR71-16 (NotRun): A risk viewer requests one Book’s aggregate while another Book's protected holdings exist. Expected: Exclude unauthorized positions, explanations and source identifiers; log only allowed scoped evidence.
