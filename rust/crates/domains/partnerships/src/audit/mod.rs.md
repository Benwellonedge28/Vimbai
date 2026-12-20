<!-- Src Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named audit module interfaces, including `agreement_evidence.rs`, `appropriation_evidence.rs`, `audit_binding.rs`, `contribution_evidence.rs`, `dissolution_evidence.rs`, `drawing_evidence.rs`, `goodwill_evidence.rs`, `group_contribution_evidence.rs`, `group_payout_evidence.rs`, `partner_evidence.rs`, `revaluation_evidence.rs`, `settlement_evidence.rs`. The pinned owner design declares `src/audit/mod.rs` at line 2386.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Release requires current access and approved edition; suspicion is an observation, not proof. Sign-off, publication, recipient delivery and legal compliance do not imply one another. Expose the mapped local interfaces: `agreement_evidence.rs`, `appropriation_evidence.rs`, `audit_binding.rs`, `contribution_evidence.rs`, `dissolution_evidence.rs`, `drawing_evidence.rs`, `goodwill_evidence.rs`, `group_contribution_evidence.rs`, `group_payout_evidence.rs`, `partner_evidence.rs`, `revaluation_evidence.rs`, `settlement_evidence.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `agreement_evidence.rs`, `appropriation_evidence.rs`, `audit_binding.rs`, `contribution_evidence.rs`, `dissolution_evidence.rs`, `drawing_evidence.rs`, `goodwill_evidence.rs`, `group_contribution_evidence.rs`, `group_payout_evidence.rs`, `partner_evidence.rs`, `revaluation_evidence.rs`, `settlement_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized partner and supporting evidence
   ↓
Src Audit module boundary
   ↓
scoped review, reporting and oversight
~~~

# Scalability

No semantic limit is imposed on eligible audit module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnverified`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `scope`, `case_evidence_ref`, `approval_ref`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Revoke a recipient after dissolution report generation but before issue. The report is not delivered or exposed by search, and the evidence chain records the denied release. In a synthetic composition fixture, import each previously qualified child (`agreement_evidence.rs`, `appropriation_evidence.rs`, `audit_binding.rs`, `contribution_evidence.rs`, `dissolution_evidence.rs`, `drawing_evidence.rs`, `goodwill_evidence.rs`, `group_contribution_evidence.rs`, `group_payout_evidence.rs`, `partner_evidence.rs`, `revaluation_evidence.rs`, `settlement_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
