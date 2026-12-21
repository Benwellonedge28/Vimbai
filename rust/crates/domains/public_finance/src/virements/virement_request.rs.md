# Ownership

This file owns virement request for Public Finance.

Exact planned placement: [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1179; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 1179 specifies src/virements/virement_request.rs.

Required behavior: Freeze two appropriation scopes, exact Money and expected revisions with original operation identity.

Reconciliation rule: A virement request descriptor preserves original source scope, requested destination reference and request edition independently from approval or execution result.

# Integration

```text
qualified fiscal authority or scoped fiscal evidence
   ↓
virement request for Public Finance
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

Historical case `PF70-04` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1535; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock office budget request V1 identifies source group S1 and destination D2; report request only with no authorized/applied outcome.

PF70-04 (NotRun): Transfer USD15 within authorised envelope while another worker commits against the original source revision. Expected: Both sides move atomically under valid authority, or neither changes; totals and original approved version remain intact.


---



### Revision 70: Virement Request For Public Finance

**Planned; NotRun.** `src/virements/virement_request.rs` is absent from `2187ba166dcc`; see [PUBLIC-FINANCE-DESIGN.md](../../PUBLIC-FINANCE-DESIGN.md), pinned blob `6eb73fd5ad2436aabd08a7981132303a6c29a08a`, line 1179.

Freeze two appropriation scopes, exact Money and expected revisions with original operation identity.

Acceptance: PF70-04 (NotRun): Transfer USD15 within authorised envelope while another worker commits against the original source revision. Expected: Both sides move atomically under valid authority, or neither changes; totals and original approved version remain intact.
