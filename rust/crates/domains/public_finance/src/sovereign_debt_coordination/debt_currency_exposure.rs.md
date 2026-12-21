# Ownership

This file owns debt currency exposure for Public Finance.

Exact planned placement: [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2167; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 2167 specifies src/sovereign_debt_coordination/debt_currency_exposure.rs.

Required behavior: Return per-currency exposures and qualified conversion basis only when supplied.

Reconciliation rule: An exposure report descriptor retains the supplied amount/currency record cut and original source-result identity independently of assessment or recommendations.

# Integration

```text
qualified fiscal authority or scoped fiscal evidence
   ↓
debt currency exposure for Public Finance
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

Historical case `PF70-09` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1540; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy archive result E1 contains externally supplied USD10 as recorded, separate result in EUR8; preserve both distinct currency fields without converting or advising.

PF70-09 (NotRun): Appropriations or treasury reports include USD100 and ZWL100 with no verified FX conversion. Expected: Show separate currencies. A synthetic qualified conversion is an explicit new view, not an unlabelled total.


---



### Revision 70: Debt Currency Exposure For Public Finance

**Planned; NotRun.** `src/sovereign_debt_coordination/debt_currency_exposure.rs` is absent from `2187ba166dcc`; see [PUBLIC-FINANCE-DESIGN.md](../../PUBLIC-FINANCE-DESIGN.md), pinned blob `6eb73fd5ad2436aabd08a7981132303a6c29a08a`, line 2167.

Return per-currency exposures and qualified conversion basis only when supplied.

Acceptance: PF70-09 (NotRun): Appropriations or treasury reports include USD100 and ZWL100 with no verified FX conversion. Expected: Show separate currencies. A synthetic qualified conversion is an explicit new view, not an unlabelled total.
