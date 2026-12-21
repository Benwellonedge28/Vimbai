<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `allocation_history_mapping.rs`, `allocation_rule_mapping.rs`, `cost_pool_mapping.rs`, `cutover_verification.rs`, `duplicate_detection.rs`, `financial_account_mapping.rs`, `financial_summary_mapping.rs`, `internal_bill_mapping.rs`, `legacy_department_mapping.rs`, `legacy_hierarchy_validation.rs`, `legacy_identity_preservation.rs`, `manager_reference_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `reconciliation.rs`, `responsibility_centre_mapping.rs`. The pinned owner design declares `src/migration/mod.rs` at line 3339.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`allocation_history_mapping`, `allocation_rule_mapping`, `cost_pool_mapping`, `cutover_verification`, `duplicate_detection`, `financial_account_mapping`, `financial_summary_mapping`, `internal_bill_mapping`, `legacy_department_mapping`, `legacy_hierarchy_validation`, `legacy_identity_preservation`, `manager_reference_mapping`, `migration_checkpoint`, `migration_plan`, `migration_validation`, `reconciliation`, `responsibility_centre_mapping`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `allocation_history_mapping.rs`, `allocation_rule_mapping.rs`, `cost_pool_mapping.rs`, `cutover_verification.rs`, `duplicate_detection.rs`, `financial_account_mapping.rs`, `financial_summary_mapping.rs`, `internal_bill_mapping.rs`, `legacy_department_mapping.rs`, `legacy_hierarchy_validation.rs`, `legacy_identity_preservation.rs`, `manager_reference_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `reconciliation.rs`, `responsibility_centre_mapping.rs`. Importing the group dispatches no work.

# Integration

~~~text
Legacy Accounting and Departmental snapshot
   ↓
Src Migration module boundary
   ↓
Validated Departmental cutover
~~~

# Scalability

No semantic limit is imposed on valid migration records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by source namespace, scoped stable key and effective interval. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage separate output and never delete the old edition during comparison. Keep manifest and durable checkpoints for rollback.

# Errors

Use typed outcomes for AmbiguousMapping / MissingReference / SemanticMismatch / ActivationBlocked. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `legacy_ref`, `target_ref`, `mapping_revision`, `receipt_ref`, `checkpoint`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Compatibility and cutover (NotRun). Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation. In a synthetic composition fixture, import each previously qualified child (`allocation_history_mapping.rs`, `allocation_rule_mapping.rs`, `cost_pool_mapping.rs`, `cutover_verification.rs`, `duplicate_detection.rs`, `financial_account_mapping.rs`, `financial_summary_mapping.rs`, `internal_bill_mapping.rs`, `legacy_department_mapping.rs`, `legacy_hierarchy_validation.rs`, `legacy_identity_preservation.rs`, `manager_reference_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `reconciliation.rs`, `responsibility_centre_mapping.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
