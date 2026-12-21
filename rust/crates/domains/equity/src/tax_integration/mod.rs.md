<!-- Src Tax Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_transaction_binding.rs`, `distribution_tax_binding.rs`, `owner_tax_context.rs`, `reporting_evidence.rs`, `treaty_evidence.rs`, `withholding_request.rs`, `withholding_result.rs`. The pinned owner design declares `src/tax_integration/mod.rs` at line 1207.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Financial recognition and tax determinations remain separately owned and require evidence. Reports preserve cutoff and do not turn proposed or legacy states into verified values. Expose the mapped local interfaces: `capital_transaction_binding.rs`, `distribution_tax_binding.rs`, `owner_tax_context.rs`, `reporting_evidence.rs`, `treaty_evidence.rs`, `withholding_request.rs`, `withholding_result.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `capital_transaction_binding.rs`, `distribution_tax_binding.rs`, `owner_tax_context.rs`, `reporting_evidence.rs`, `treaty_evidence.rs`, `withholding_request.rs`, `withholding_result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified register facts and scoped review
   ↓
Src Tax Integration interface composition
   ↓
Accounting, Ledger Services receipt lookup and authorized views
~~~

# Scalability

No semantic limit is imposed on eligible tax integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnknown`, `PolicyUnqualified`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `register_event_ref`, `recognition_ref`, `posting_receipt_ref`, `report_revision`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. For this module, compare closure over `capital_transaction_binding.rs`, `distribution_tax_binding.rs`, `owner_tax_context.rs`, `reporting_evidence.rs`, `treaty_evidence.rs`, `withholding_request.rs`, `withholding_result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
