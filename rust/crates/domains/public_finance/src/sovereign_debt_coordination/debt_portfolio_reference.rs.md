# Ownership

This file owns debt portfolio reference for Public Finance.

Exact planned placement: [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2157; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 2157 specifies src/sovereign_debt_coordination/debt_portfolio_reference.rs.

Required behavior: Link Treasury owner register and as-of cut. Keep debt approvals, draw, service and forecasts separate.

Reconciliation rule: An opaque portfolio reference descriptor preserves the supplied portfolio identity and version without calculating exposures or recommending financial action.

# Integration

```text
qualified fiscal authority or scoped fiscal evidence
   ↓
debt portfolio reference for Public Finance
   ↓
authorised budget, Treasury or fiscal reporting consumer
```

# Scalability

No semantic limit is imposed on qualified fiscal periods, budget lines or commitments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, fiscal cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, fiscal period, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `PF70-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1542; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A mock archival record links portfolio P1 edition 4; later edition 5 does not change the historical reference to edition 4.

PF70-11 (NotRun): A borrowing ceiling, signed facility, verified draw and guarantee call occur independently. Expected: Separate available legal authority, debt exposure, received cash and guarantee liability assessment. No automatic debt or posting from approval.


---



### Revision 70: Debt Portfolio Reference For Public Finance

**Planned; NotRun.** `src/sovereign_debt_coordination/debt_portfolio_reference.rs` is absent from `2187ba166dcc`; see [PUBLIC-FINANCE-DESIGN.md](../../PUBLIC-FINANCE-DESIGN.md), pinned blob `6eb73fd5ad2436aabd08a7981132303a6c29a08a`, line 2157.

Link Treasury owner register and as-of cut. Keep debt approvals, draw, service and forecasts separate.

Acceptance: PF70-11 (NotRun): A borrowing ceiling, signed facility, verified draw and guarantee call occur independently. Expected: Separate available legal authority, debt exposure, received cash and guarantee liability assessment. No automatic debt or posting from approval.
