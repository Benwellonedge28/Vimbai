<!-- Src Reporting Integration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting integration module interfaces, including `audit_dashboard_dataset.rs`, `audit_report_contract.rs`, `compliance_dataset.rs`, `evidence_manifest_contract.rs`, `finding_summary_dataset.rs`, `procedure_progress_dataset.rs`, `remediation_dataset.rs`, `report_distribution_request.rs`, `report_rendering_request.rs`. The pinned owner design declares `src/reporting_integration/mod.rs` at line 3221.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate generated, approved, issued, transmitted and accepted reports. An alert or event alone cannot establish a finding. Pin completeness cutoff for continuous observations and never silently replace issued material. Expose only the mapped child interfaces from this root: `audit_dashboard_dataset.rs`, `audit_report_contract.rs`, `compliance_dataset.rs`, `evidence_manifest_contract.rs`, `finding_summary_dataset.rs`, `procedure_progress_dataset.rs`, `remediation_dataset.rs`, `report_distribution_request.rs`, `report_rendering_request.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `audit_dashboard_dataset.rs`, `audit_report_contract.rs`, `compliance_dataset.rs`, `evidence_manifest_contract.rs`, `finding_summary_dataset.rs`, `procedure_progress_dataset.rs`, `remediation_dataset.rs`, `report_distribution_request.rs`, `report_rendering_request.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed audit snapshots and underlying receipts
   ↓
Src Reporting Integration module boundary
   ↓
reporting and evidence consumers
~~~

# Scalability

No semantic limit is imposed on eligible reporting integration module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `CoverageIncomplete`, `IssuanceDenied`, `DeliveryUnverified`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ReportId`, `SnapshotId`, `Edition`, `Watermark`, `Coverage`, `ApprovalRef`, `DeliveryEvidence`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Generate a report with complete local data and approve its edition. Delivery without receiver evidence stays SentUnconfirmed; a newly admitted record appears only in a later snapshot. In a synthetic composition fixture, import each previously qualified child (`audit_dashboard_dataset.rs`, `audit_report_contract.rs`, `compliance_dataset.rs`, `evidence_manifest_contract.rs`, `finding_summary_dataset.rs`, `procedure_progress_dataset.rs`, `remediation_dataset.rs`, `report_distribution_request.rs`, `report_rendering_request.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
