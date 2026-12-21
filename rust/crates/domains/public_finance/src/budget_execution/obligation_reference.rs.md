# Ownership

This file owns obligation reference for Public Finance.

Exact planned placement: [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1262; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 1262 specifies src/budget_execution/obligation_reference.rs.

Required behavior: Attach qualified owner obligation and accounting status; statutory permission alone is not liability recognition.

Reconciliation rule: A supplied obligation descriptor preserves source owner reference and version independently from payment or recognized ledger effects.

# Integration

```text
qualified fiscal authority or scoped fiscal evidence
   ↓
obligation reference for Public Finance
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

Historical case `PF70-08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1539; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy public library project record cites obligation O1 revision 2 and no settlement or journal receipt; read O1 and both statuses unknown.

PF70-08 (NotRun): Payment request and bank confirmation arrive in stages after accounting recognised an obligation. Expected: Respect cash, payment and posted states independently. Request is not settlement; cash confirmation is not journal proof.


---



### Revision 70: Obligation Reference For Public Finance

**Planned; NotRun.** `src/budget_execution/obligation_reference.rs` is absent from `2187ba166dcc`; see [PUBLIC-FINANCE-DESIGN.md](../../PUBLIC-FINANCE-DESIGN.md), pinned blob `6eb73fd5ad2436aabd08a7981132303a6c29a08a`, line 1262.

Attach qualified owner obligation and accounting status; statutory permission alone is not liability recognition.

Acceptance: PF70-08 (NotRun): Payment request and bank confirmation arrive in stages after accounting recognised an obligation. Expected: Respect cash, payment and posted states independently. Request is not settlement; cash confirmation is not journal proof.
