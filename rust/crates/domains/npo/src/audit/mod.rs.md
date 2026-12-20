<!-- Src Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named audit module interfaces, including `audit_context.rs`, `audit_finding_binding.rs`, `beneficiary_evidence.rs`, `corrective_action_binding.rs`, `donation_evidence.rs`, `expenditure_evidence.rs`, `fund_evidence.rs`, `governance_evidence.rs`, `grant_evidence.rs`, `impact_evidence.rs`, `internal_control_binding.rs`, `programme_evidence.rs`, `restriction_evidence.rs`. The pinned owner design declares `src/audit/mod.rs` at line 1873.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. Expose the mapped local interfaces: `audit_context.rs`, `audit_finding_binding.rs`, `beneficiary_evidence.rs`, `corrective_action_binding.rs`, `donation_evidence.rs`, `expenditure_evidence.rs`, `fund_evidence.rs`, `governance_evidence.rs`, `grant_evidence.rs`, `impact_evidence.rs`, `internal_control_binding.rs`, `programme_evidence.rs`, `restriction_evidence.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `audit_context.rs`, `audit_finding_binding.rs`, `beneficiary_evidence.rs`, `corrective_action_binding.rs`, `donation_evidence.rs`, `expenditure_evidence.rs`, `fund_evidence.rs`, `governance_evidence.rs`, `grant_evidence.rs`, `impact_evidence.rs`, `internal_control_binding.rs`, `programme_evidence.rs`, `restriction_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified outcomes, reporting framework and reviewed evidence
   ↓
Src Audit module boundary
   ↓
authorized stakeholders and oversight review
~~~

# Scalability

No semantic limit is imposed on eligible audit module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientObservation`, `UnapprovedDisclosure`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `indicator_edition`, `cohort_cutoff`, `observed_result_ref`, `report_revision`, `publication_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance. In a synthetic composition fixture, import each previously qualified child (`audit_context.rs`, `audit_finding_binding.rs`, `beneficiary_evidence.rs`, `corrective_action_binding.rs`, `donation_evidence.rs`, `expenditure_evidence.rs`, `fund_evidence.rs`, `governance_evidence.rs`, `grant_evidence.rs`, `impact_evidence.rs`, `internal_control_binding.rs`, `programme_evidence.rs`, `restriction_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
