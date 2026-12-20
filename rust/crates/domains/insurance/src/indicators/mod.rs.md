<!-- Src Indicators interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `claim_processing_duration.rs`, `claims_frequency_input.rs`, `claims_severity_input.rs`, `combined_ratio_result.rs`, `expense_ratio_result.rs`, `indicator_provenance.rs`, `lapse_rate_result.rs`, `loss_ratio_result.rs`, `renewal_rate_result.rs`, `retention_rate_result.rs`. The pinned owner design declares `src/indicators/mod.rs` at line 1041.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Independently qualify disclosure, recognition, posting and delivery; prohibit inferred authorization or fabricated compliance status. Expose only mapped local interfaces: `claim_processing_duration.rs`, `claims_frequency_input.rs`, `claims_severity_input.rs`, `combined_ratio_result.rs`, `expense_ratio_result.rs`, `indicator_provenance.rs`, `lapse_rate_result.rs`, `loss_ratio_result.rs`, `renewal_rate_result.rs`, `retention_rate_result.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `claim_processing_duration.rs`, `claims_frequency_input.rs`, `claims_severity_input.rs`, `combined_ratio_result.rs`, `expense_ratio_result.rs`, `indicator_provenance.rs`, `lapse_rate_result.rs`, `loss_ratio_result.rs`, `renewal_rate_result.rs`, `retention_rate_result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized business facts and signed-off policy references
   ↓
Src Indicators interface composition
   ↓
scoped reporting and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible indicators module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `UnverifiedEffect`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_edition`, `disclosure_scope`, `approval_ref`, `recognition_candidate_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A report is assembled but approval is withheld: it cannot be published or transmitted; a report totals snapshot cannot prove a Ledger Services receipt. For this module, compare closure over `claim_processing_duration.rs`, `claims_frequency_input.rs`, `claims_severity_input.rs`, `combined_ratio_result.rs`, `expense_ratio_result.rs`, `indicator_provenance.rs`, `lapse_rate_result.rs`, `loss_ratio_result.rs`, `renewal_rate_result.rs`, `retention_rate_result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
