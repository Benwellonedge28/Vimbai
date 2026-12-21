# Ownership

This file owns warrant validity for Public Finance.

Exact planned placement: [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1207; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 1207 specifies src/warrants/warrant_validity.rs.

Required behavior: Check effective time, expiry and revocation against pinned governing event cut.

Reconciliation rule: A validity descriptor preserves supplied effective-range metadata, reviewed document edition and observed status without making a statutory determination.

# Integration

```text
qualified fiscal authority or scoped fiscal evidence
   ↓
warrant validity for Public Finance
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

Historical case `PF70-06` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1537; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Fictional record W1 references supplied date range D1 and review missing; retain D1 and review unresolved.

PF70-06 (NotRun): A warrant was valid at drafting but revoked or expired before expenditure validation. Expected: Recheck governing cut and scope at protected decision; prior draft persists without releasing commitment or payment.


---



### Revision 70: Warrant Validity For Public Finance

**Planned; NotRun.** `src/warrants/warrant_validity.rs` is absent from `2187ba166dcc`; see [PUBLIC-FINANCE-DESIGN.md](../../PUBLIC-FINANCE-DESIGN.md), pinned blob `6eb73fd5ad2436aabd08a7981132303a6c29a08a`, line 1207.

Check effective time, expiry and revocation against pinned governing event cut.

Acceptance: PF70-06 (NotRun): A warrant was valid at drafting but revoked or expired before expenditure validation. Expected: Recheck governing cut and scope at protected decision; prior draft persists without releasing commitment or payment.
