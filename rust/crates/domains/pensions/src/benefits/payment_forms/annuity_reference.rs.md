<!-- Annuity Reference completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the annuity reference contract for Pensions `benefits/payment_forms`. The pinned owner design declares `src/benefits/payment_forms/annuity_reference.rs` at line 908.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. For annuity reference, pin the benefits / payment forms record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
approved rule edition and member evidence
   ↓
Annuity Reference completeness evidence
   ↓
benefit review and authorized settlement observer
~~~

# Scalability

No semantic limit is imposed on eligible annuity reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EntitlementUnqualified`, `TransferUnconfirmed`, `DecisionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A transfer of USD500 is approved and the receiving scheme acknowledges a request only; neither final acceptance nor settlement may be recorded. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `decision_ref`, `member_ref`, `transfer_ref` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
