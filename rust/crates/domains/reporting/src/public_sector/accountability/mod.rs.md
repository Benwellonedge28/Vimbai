<!-- Src Public Sector Accountability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `parliamentary_report_binding.rs`, `programme_expenditure_report.rs`, `public_asset_report.rs`, `public_debt_report.rs`, `public_disclosure_binding.rs`, `service_delivery_report.rs`. The pinned owner design declares `src/public_sector/accountability/mod.rs` at line 1332.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Maintain each Book, institution and sector's chosen measures without embedding domain authority. Planned, observed, approved, accepted, paid and posted events remain different. Protect personal fields in reports and summaries. Expose only declared child interfaces: `parliamentary_report_binding.rs`, `programme_expenditure_report.rs`, `public_asset_report.rs`, `public_debt_report.rs`, `public_disclosure_binding.rs`, `service_delivery_report.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `parliamentary_report_binding.rs`, `programme_expenditure_report.rs`, `public_asset_report.rs`, `public_debt_report.rs`, `public_disclosure_binding.rs`, `service_delivery_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified business-owner datasets
   ↓
Src Public Sector Accountability interface composition
   ↓
sector and Book reporting consumers
~~~

# Scalability

No semantic limit is imposed on eligible public sector / accountability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnverified`, `OwnerScopeMismatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DatasetRef`, `Edition`, `SourceOwner`, `Scope`, `ApparentState`, `VerifiedStatus`, `AmountOrQuantity`, `DisclosurePolicy`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A report shows 10 dispatched, 7 accepted and 3 pending. Dispatch does not create accepted quantities, revenue or published assurance. For this module, compare closure over `parliamentary_report_binding.rs`, `programme_expenditure_report.rs`, `public_asset_report.rs`, `public_debt_report.rs`, `public_disclosure_binding.rs`, `service_delivery_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
