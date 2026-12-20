<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `external_claim_import.rs`, `external_policy_import.rs`, `external_reinsurance_import.rs`, `legacy_claim_amount.rs`, `legacy_claim_status.rs`, `legacy_coverage_limit.rs`, `legacy_insurance_claim.rs`, `legacy_policy_reference.rs`, `legacy_supporting_documents.rs`, `migration_validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 1239.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. Expose only mapped local interfaces: `external_claim_import.rs`, `external_policy_import.rs`, `external_reinsurance_import.rs`, `legacy_claim_amount.rs`, `legacy_claim_status.rs`, `legacy_coverage_limit.rs`, `legacy_insurance_claim.rs`, `legacy_policy_reference.rs`, `legacy_supporting_documents.rs`, `migration_validation.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `external_claim_import.rs`, `external_policy_import.rs`, `external_reinsurance_import.rs`, `legacy_claim_amount.rs`, `legacy_claim_status.rs`, `legacy_coverage_limit.rs`, `legacy_insurance_claim.rs`, `legacy_policy_reference.rs`, `legacy_supporting_documents.rs`, `migration_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
durable legacy and current operation evidence
   ↓
Src Migration module boundary
   ↓
qualification and corrective review
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnresolvedOperation`, `SourceLinkMismatch`, `UnsupportedLegacyState`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked. In a synthetic composition fixture, import each previously qualified child (`external_claim_import.rs`, `external_policy_import.rs`, `external_reinsurance_import.rs`, `legacy_claim_amount.rs`, `legacy_claim_status.rs`, `legacy_coverage_limit.rs`, `legacy_insurance_claim.rs`, `legacy_policy_reference.rs`, `legacy_supporting_documents.rs`, `migration_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
