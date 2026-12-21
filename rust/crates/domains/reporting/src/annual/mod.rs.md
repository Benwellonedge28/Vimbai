<!-- Src Annual interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annual_report_approval.rs`, `annual_report_definition.rs`, `annual_report_package.rs`, `auditor_report_binding.rs`, `condensed_statement_binding.rs`, `financial_statement_section.rs`, `governance_section.rs`, `interim_comparatives.rs`, `interim_disclosures.rs`, `interim_financial_statements.rs`, `interim_report_definition.rs`, `interim_report_package.rs`, `management_review.rs`, `organisation_overview.rs`, `risk_section.rs`, `sustainability_section.rs`. The pinned owner design declares `src/annual/mod.rs` at line 1558.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Generated, reviewed, approved, issued and distributed are independent states. A material change creates a new edition and approval. Issued history stays immutable with qualified correction references; verification is scoped. Expose only declared child interfaces: `annual_report_approval.rs`, `annual_report_definition.rs`, `annual_report_package.rs`, `auditor_report_binding.rs`, `condensed_statement_binding.rs`, `financial_statement_section.rs`, `governance_section.rs`, `interim_comparatives.rs`, `interim_disclosures.rs`, `interim_financial_statements.rs`, `interim_report_definition.rs`, `interim_report_package.rs`, `management_review.rs`, `organisation_overview.rs`, `risk_section.rs`, `sustainability_section.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `annual_report_approval.rs`, `annual_report_definition.rs`, `annual_report_package.rs`, `auditor_report_binding.rs`, `condensed_statement_binding.rs`, `financial_statement_section.rs`, `governance_section.rs`, `interim_comparatives.rs`, `interim_disclosures.rs`, `interim_financial_statements.rs`, `interim_report_definition.rs`, `interim_report_package.rs`, `management_review.rs`, `organisation_overview.rs`, `risk_section.rs`, `sustainability_section.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified report edition, review and approval
   ↓
Src Annual interface composition
   ↓
issued edition and qualified audience
~~~

# Scalability

No semantic limit is imposed on eligible annual module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `AudienceMismatch`, `IssueDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `ApprovalReceipt`, `RequiredReview`, `PolicyEdition`, `Audience`, `PublicationReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve R1, change its content and attempt to issue R2. R1 cannot authorize R2 and remains readable unchanged to its permitted audience. For this module, compare closure over `annual_report_approval.rs`, `annual_report_definition.rs`, `annual_report_package.rs`, `auditor_report_binding.rs`, `condensed_statement_binding.rs`, `financial_statement_section.rs`, `governance_section.rs`, `interim_comparatives.rs`, `interim_disclosures.rs`, `interim_financial_statements.rs`, `interim_report_definition.rs`, `interim_report_package.rs`, `management_review.rs`, `organisation_overview.rs`, `risk_section.rs`, `sustainability_section.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
