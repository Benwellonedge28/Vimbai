<!-- Src Continuous Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named continuous audit module interfaces, including `affected_assertion.rs`, `affected_control.rs`, `continuous_assurance_status.rs`, `continuous_audit_programme.rs`, `continuous_audit_result.rs`, `continuous_audit_scope.rs`, `continuous_evidence.rs`, `continuous_exception.rs`, `event_subscription_contract.rs`, `historical_reassessment.rs`, `monitoring_rule.rs`, `procedure_trigger.rs`, `procedure_watermark.rs`. The pinned owner design declares `src/continuous_audit/mod.rs` at line 2798.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate generated, approved, issued, transmitted and accepted reports. An alert or event alone cannot establish a finding. Pin completeness cutoff for continuous observations and never silently replace issued material. Expose only the mapped child interfaces from this root: `affected_assertion.rs`, `affected_control.rs`, `continuous_assurance_status.rs`, `continuous_audit_programme.rs`, `continuous_audit_result.rs`, `continuous_audit_scope.rs`, `continuous_evidence.rs`, `continuous_exception.rs`, `event_subscription_contract.rs`, `historical_reassessment.rs`, `incremental_procedure.rs`, `monitoring_rule.rs`, `procedure_trigger.rs`, `procedure_watermark.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `affected_assertion.rs`, `affected_control.rs`, `continuous_assurance_status.rs`, `continuous_audit_programme.rs`, `continuous_audit_result.rs`, `continuous_audit_scope.rs`, `continuous_evidence.rs`, `continuous_exception.rs`, `event_subscription_contract.rs`, `historical_reassessment.rs`, `monitoring_rule.rs`, `procedure_trigger.rs`, `procedure_watermark.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed audit snapshots and underlying receipts
   ↓
Src Continuous Audit module boundary
   ↓
reporting and evidence consumers
~~~

# Scalability

No semantic limit is imposed on eligible continuous audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `CoverageIncomplete`, `IssuanceDenied`, `DeliveryUnverified`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ReportId`, `SnapshotId`, `Edition`, `Watermark`, `Coverage`, `ApprovalRef`, `DeliveryEvidence`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Generate a report with complete local data and approve its edition. Delivery without receiver evidence stays SentUnconfirmed; a newly admitted record appears only in a later snapshot. In a synthetic composition fixture, import each previously qualified child (`affected_assertion.rs`, `affected_control.rs`, `continuous_assurance_status.rs`, `continuous_audit_programme.rs`, `continuous_audit_result.rs`, `continuous_audit_scope.rs`, `continuous_evidence.rs`, `continuous_exception.rs`, `event_subscription_contract.rs`, `historical_reassessment.rs`, `monitoring_rule.rs`, `procedure_trigger.rs`, `procedure_watermark.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
