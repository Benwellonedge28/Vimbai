<!-- Taxation tax control account binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax control account binding contract for Taxation `reconciliation/financial`. The planned target `src/reconciliation/financial/tax_control_account_binding.rs` appears in the pinned master at source line 2445.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Expired or disputed obligation status does not prove adjudication. Payments received, externally confirmed, applied and recognized are independent. Refund, correction or penalty candidates are inert; no actual remittance, appeal or filing is executed. Preserve original assessed amounts and explicit signed delta. For tax control account binding, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

# Integration

~~~text
qualified original assessed records and owner receipts
   ↓
Taxation tax control account binding contract
   ↓
reconciled assessment movements and case review
~~~

# Scalability

No semantic limit is imposed on eligible tax control account binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `ApplicationUnknown`, `AdjustmentDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AssessmentId`, `OriginalOperationId`, `Currency`, `ExactAmount`, `SettlementRef`, `ApplicationRef`, `AdjustmentRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A verified USD 6 payment against USD 10 due is unapplied and does not reduce outstanding yet. Once applied to correct obligation, USD 4 remains. Replaying original application changes nothing. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for tax control account binding from another Book or owner revision. The current tax control account binding evidence must not qualify, even with equal values; neither record is rewritten.
