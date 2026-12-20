<!-- Src Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named audit module interfaces, including `approval_evidence.rs`, `artifact_integrity_binding.rs`, `audit_binding.rs`, `calculation_version_evidence.rs`, `definition_version_evidence.rs`, `distribution_evidence.rs`, `publication_evidence.rs`, `regulatory_submission_evidence.rs`, `report_composition_evidence.rs`, `report_request_evidence.rs`, `revision_evidence.rs`, `source_snapshot_evidence.rs`, `validation_evidence.rs`. The pinned owner design declares `src/audit/mod.rs` at line 2859.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Reconcile each qualified owner identity and coverage; valid format or byte integrity is not assurance of correctness or authority. Apply current audience rules, protective minimization and opaque denial for sensitive scope. Expose only declared child interfaces: `approval_evidence.rs`, `artifact_integrity_binding.rs`, `audit_binding.rs`, `calculation_version_evidence.rs`, `definition_version_evidence.rs`, `distribution_evidence.rs`, `publication_evidence.rs`, `regulatory_submission_evidence.rs`, `report_composition_evidence.rs`, `report_request_evidence.rs`, `revision_evidence.rs`, `source_snapshot_evidence.rs`, `validation_evidence.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `approval_evidence.rs`, `artifact_integrity_binding.rs`, `audit_binding.rs`, `calculation_version_evidence.rs`, `definition_version_evidence.rs`, `distribution_evidence.rs`, `publication_evidence.rs`, `regulatory_submission_evidence.rs`, `report_composition_evidence.rs`, `report_request_evidence.rs`, `revision_evidence.rs`, `source_snapshot_evidence.rs`, `validation_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified source-owner decisions and protected evidence
   ↓
Src Audit module boundary
   ↓
independent verifier and authorized output readers
~~~

# Scalability

No semantic limit is imposed on eligible audit module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageMissing`, `VerifiedOwnerMissing`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Revision`, `Scope`, `PolicyEdition`, `GrantedPurpose`, `EvidenceCoverage`, `VerificationOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A revoked user cannot obtain title/row count/body after caching. A verified digest on incomplete inputs still yields incomplete verification. In a synthetic composition fixture, import each previously qualified child (`approval_evidence.rs`, `artifact_integrity_binding.rs`, `audit_binding.rs`, `calculation_version_evidence.rs`, `definition_version_evidence.rs`, `distribution_evidence.rs`, `publication_evidence.rs`, `regulatory_submission_evidence.rs`, `report_composition_evidence.rs`, `report_request_evidence.rs`, `revision_evidence.rs`, `source_snapshot_evidence.rs`, `validation_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
