# Ownership

This file owns scenario assumptions for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 742; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 742 specifies src/scenarios/scenario_assumptions.rs.

Required behavior: Pin assumed parameters and their range with source cut; simulation never promotes an assumption into observed fact.

Reconciliation rule: A scenario metadata record preserves supplied hypothetical assumption-reference edition apart from any observed real result.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
scenario assumptions for Risk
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

Historical case `IR71-13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1566; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy office-planning scenario S1 references assumption A2 and has no real observation; retain A2 and observed result missing.

IR71-13 (NotRun): A simulated adverse scenario implies projected loss, followed by owner evidence of no real claim. Expected: Keep hypothetical loss separate from incident, provision and posting. Re-running same seeded inputs reproduces evidence.


---



### Revision 71: Scenario Assumptions For Risk

**Planned; NotRun.** `src/scenarios/scenario_assumptions.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 742.

Pin assumed parameters and their range with source cut; simulation never promotes an assumption into observed fact.

Acceptance: IR71-13 (NotRun): A simulated adverse scenario implies projected loss, followed by owner evidence of no real claim. Expected: Keep hypothetical loss separate from incident, provision and posting. Re-running same seeded inputs reproduces evidence.
