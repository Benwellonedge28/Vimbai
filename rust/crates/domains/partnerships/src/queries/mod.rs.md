<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `agreement_lookup.rs`, `appropriation_history.rs`, `contribution_lookup.rs`, `dissolution_lookup.rs`, `effective_agreement.rs`, `entitlement_lookup.rs`, `group_contribution_history.rs`, `group_lookup.rs`, `group_membership_lookup.rs`, `group_payout_schedule.rs`, `historical_snapshot.rs`, `outstanding_commitments.rs`, `pagination_binding.rs`, `partner_history.rs`, `partner_lookup.rs`, `partnership_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2341.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Release requires current access and approved edition; suspicion is an observation, not proof. Sign-off, publication, recipient delivery and legal compliance do not imply one another. Expose the mapped local interfaces: `agreement_lookup.rs`, `appropriation_history.rs`, `contribution_lookup.rs`, `dissolution_lookup.rs`, `effective_agreement.rs`, `entitlement_lookup.rs`, `group_contribution_history.rs`, `group_lookup.rs`, `group_membership_lookup.rs`, `group_payout_schedule.rs`, `historical_snapshot.rs`, `outstanding_commitments.rs`, `pagination_binding.rs`, `partner_history.rs`, `partner_lookup.rs`, `partnership_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `agreement_lookup.rs`, `appropriation_history.rs`, `contribution_lookup.rs`, `dissolution_lookup.rs`, `effective_agreement.rs`, `entitlement_lookup.rs`, `group_contribution_history.rs`, `group_lookup.rs`, `group_membership_lookup.rs`, `group_payout_schedule.rs`, `historical_snapshot.rs`, `outstanding_commitments.rs`, `pagination_binding.rs`, `partner_history.rs`, `partner_lookup.rs`, `partnership_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized partner and supporting evidence
   ↓
Src Queries module boundary
   ↓
scoped review, reporting and oversight
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EvidenceUnverified`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `scope`, `case_evidence_ref`, `approval_ref`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Revoke a recipient after dissolution report generation but before issue. The report is not delivered or exposed by search, and the evidence chain records the denied release. In a synthetic composition fixture, import each previously qualified child (`agreement_lookup.rs`, `appropriation_history.rs`, `contribution_lookup.rs`, `dissolution_lookup.rs`, `effective_agreement.rs`, `entitlement_lookup.rs`, `group_contribution_history.rs`, `group_lookup.rs`, `group_membership_lookup.rs`, `group_payout_schedule.rs`, `historical_snapshot.rs`, `outstanding_commitments.rs`, `pagination_binding.rs`, `partner_history.rs`, `partner_lookup.rs`, `partnership_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
