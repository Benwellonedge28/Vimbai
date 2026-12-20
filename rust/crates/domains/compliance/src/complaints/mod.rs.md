<!-- Src Complaints interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `anonymous_report.rs`, `complaint_assignment.rs`, `complaint_category.rs`, `complaint_deadline.rs`, `complaint_escalation.rs`, `complaint_resolution.rs`, `complaint_response.rs`, `complaint_subject_reference.rs`, `compliance_complaint.rs`, `confidential_report.rs`, `disclosure_access_policy_reference.rs`, `investigation_reference.rs`, `protected_disclosure.rs`, `protected_disclosure_evidence.rs`, `reporter_protection_requirement.rs`, `retaliation_monitoring_requirement.rs`. The pinned owner design declares `src/complaints/mod.rs` at line 2024.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

An allegation, recommendation, assigned correction, control implementation and independent verification are different. No autonomous punitive action, contact or change in user's financial/legal/employee status. Report protected case metadata only within scope. Expose mapped local interfaces: `anonymous_report.rs`, `complaint_assignment.rs`, `complaint_category.rs`, `complaint_deadline.rs`, `complaint_escalation.rs`, `complaint_resolution.rs`, `complaint_response.rs`, `complaint_subject_reference.rs`, `compliance_complaint.rs`, `confidential_report.rs`, `disclosure_access_policy_reference.rs`, `investigation_reference.rs`, `protected_disclosure.rs`, `protected_disclosure_evidence.rs`, `reporter_protection_requirement.rs`, `retaliation_monitoring_requirement.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `anonymous_report.rs`, `complaint_assignment.rs`, `complaint_category.rs`, `complaint_deadline.rs`, `complaint_escalation.rs`, `complaint_resolution.rs`, `complaint_response.rs`, `complaint_subject_reference.rs`, `compliance_complaint.rs`, `confidential_report.rs`, `disclosure_access_policy_reference.rs`, `investigation_reference.rs`, `protected_disclosure.rs`, `protected_disclosure_evidence.rs`, `reporter_protection_requirement.rs`, `retaliation_monitoring_requirement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified raised issues and supervised reviewed actions
   ↓
Src Complaints interface composition
   ↓
case history, independent retest and governance
~~~

# Scalability

No semantic limit is imposed on eligible complaints module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewRequired`, `RemediationUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CaseId`, `FindingRef`, `Scope`, `OwnerRef`, `ActionRevision`, `RetestRef`, `ReviewEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Management records a correction as done, but independent retest still fails. Keep the issue open; no automatic punitive decision or false closure. For this module, compare closure over `anonymous_report.rs`, `complaint_assignment.rs`, `complaint_category.rs`, `complaint_deadline.rs`, `complaint_escalation.rs`, `complaint_resolution.rs`, `complaint_response.rs`, `complaint_subject_reference.rs`, `compliance_complaint.rs`, `confidential_report.rs`, `disclosure_access_policy_reference.rs`, `investigation_reference.rs`, `protected_disclosure.rs`, `protected_disclosure_evidence.rs`, `reporter_protection_requirement.rs`, `retaliation_monitoring_requirement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
