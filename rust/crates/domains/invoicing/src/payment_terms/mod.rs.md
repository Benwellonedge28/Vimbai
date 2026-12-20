<!-- Src Payment Terms interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `business_day_adjustment.rs`, `deferred_payment.rs`, `due_date_calculation.rs`, `early_payment_terms.rs`, `grace_period.rs`, `immediate_payment.rs`, `installment_schedule.rs`, `payment_term.rs`, `payment_term_override.rs`, `payment_term_registry.rs`, `payment_term_snapshot.rs`. The pinned owner design declares `src/payment_terms/mod.rs` at line 1196.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Expose declared child interfaces: `business_day_adjustment.rs`, `deferred_payment.rs`, `due_date_calculation.rs`, `early_payment_terms.rs`, `grace_period.rs`, `immediate_payment.rs`, `installment_schedule.rs`, `payment_term.rs`, `payment_term_override.rs`, `payment_term_registry.rs`, `payment_term_snapshot.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `business_day_adjustment.rs`, `deferred_payment.rs`, `due_date_calculation.rs`, `early_payment_terms.rs`, `grace_period.rs`, `immediate_payment.rs`, `installment_schedule.rs`, `payment_term.rs`, `payment_term_override.rs`, `payment_term_registry.rs`, `payment_term_snapshot.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Src Payment Terms interface composition
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible payment terms module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. For this module, compare closure over `business_day_adjustment.rs`, `deferred_payment.rs`, `due_date_calculation.rs`, `early_payment_terms.rs`, `grace_period.rs`, `immediate_payment.rs`, `installment_schedule.rs`, `payment_term.rs`, `payment_term_override.rs`, `payment_term_registry.rs`, `payment_term_snapshot.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
