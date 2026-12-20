<!-- Src Charges Types interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `administrative_charge.rs`, `contractual_charge.rs`, `convenience_charge.rs`, `delivery_charge.rs`, `handling_charge.rs`, `late_payment_charge.rs`, `service_charge.rs`. The pinned owner design declares `src/charges/types/mod.rs` at line 841.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Expose declared child interfaces: `administrative_charge.rs`, `contractual_charge.rs`, `convenience_charge.rs`, `delivery_charge.rs`, `handling_charge.rs`, `late_payment_charge.rs`, `service_charge.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `administrative_charge.rs`, `contractual_charge.rs`, `convenience_charge.rs`, `delivery_charge.rs`, `handling_charge.rs`, `late_payment_charge.rs`, `service_charge.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Src Charges Types interface composition
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible charges / types module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. For this module, compare closure over `administrative_charge.rs`, `contractual_charge.rs`, `convenience_charge.rs`, `delivery_charge.rs`, `handling_charge.rs`, `late_payment_charge.rs`, `service_charge.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
