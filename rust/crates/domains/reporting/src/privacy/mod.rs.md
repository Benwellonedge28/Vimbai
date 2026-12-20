<!-- Src Privacy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregation_privacy_binding.rs`, `anonymisation_binding.rs`, `data_minimisation.rs`, `disclosure_policy_binding.rs`, `disclosure_scope.rs`, `export_privacy_validation.rs`, `field_redaction_binding.rs`, `inference_risk_binding.rs`, `privacy_evidence.rs`, `recipient_specific_projection.rs`, `report_data_classification.rs`, `retention_policy_binding.rs`, `row_redaction_binding.rs`, `sensitive_field_binding.rs`. The pinned owner design declares `src/privacy/mod.rs` at line 2551.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reconcile each qualified owner identity and coverage; valid format or byte integrity is not assurance of correctness or authority. Apply current audience rules, protective minimization and opaque denial for sensitive scope. Expose only declared child interfaces: `aggregation_privacy_binding.rs`, `anonymisation_binding.rs`, `data_minimisation.rs`, `disclosure_policy_binding.rs`, `disclosure_scope.rs`, `export_privacy_validation.rs`, `field_redaction_binding.rs`, `inference_risk_binding.rs`, `privacy_evidence.rs`, `recipient_specific_projection.rs`, `report_data_classification.rs`, `retention_policy_binding.rs`, `row_redaction_binding.rs`, `sensitive_field_binding.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `aggregation_privacy_binding.rs`, `anonymisation_binding.rs`, `data_minimisation.rs`, `disclosure_policy_binding.rs`, `disclosure_scope.rs`, `export_privacy_validation.rs`, `field_redaction_binding.rs`, `inference_risk_binding.rs`, `privacy_evidence.rs`, `recipient_specific_projection.rs`, `report_data_classification.rs`, `retention_policy_binding.rs`, `row_redaction_binding.rs`, `sensitive_field_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified source-owner decisions and protected evidence
   ↓
Src Privacy interface composition
   ↓
independent verifier and authorized output readers
~~~

# Scalability

No semantic limit is imposed on eligible privacy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageMissing`, `VerifiedOwnerMissing`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Revision`, `Scope`, `PolicyEdition`, `GrantedPurpose`, `EvidenceCoverage`, `VerificationOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A revoked user cannot obtain title/row count/body after caching. A verified digest on incomplete inputs still yields incomplete verification. For this module, compare closure over `aggregation_privacy_binding.rs`, `anonymisation_binding.rs`, `data_minimisation.rs`, `disclosure_policy_binding.rs`, `disclosure_scope.rs`, `export_privacy_validation.rs`, `field_redaction_binding.rs`, `inference_risk_binding.rs`, `privacy_evidence.rs`, `recipient_specific_projection.rs`, `report_data_classification.rs`, `retention_policy_binding.rs`, `row_redaction_binding.rs`, `sensitive_field_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
