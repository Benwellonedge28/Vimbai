<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `historical_record_preservation.rs`, `legacy_classification_mapping.rs`, `legacy_employee_identity_mapping.rs`, `legacy_enrolment_mapping.rs`, `legacy_entitlement_reconstruction.rs`, `legacy_leave_mapping.rs`, `legacy_leave_quantity_conversion.rs`, `legacy_plan_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `reconciliation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 3577.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve exact original values, employee/plan IDs, time basis, historical coverage and all authoritative receipts. Reject ambiguous duration units, mismatched owner links and unknown IDs even with equal totals; leave old readers/writers qualified until controlled cutover. Expose these declared child interfaces: `cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `historical_record_preservation.rs`, `legacy_classification_mapping.rs`, `legacy_employee_identity_mapping.rs`, `legacy_enrolment_mapping.rs`, `legacy_entitlement_reconstruction.rs`, `legacy_leave_mapping.rs`, `legacy_leave_quantity_conversion.rs`, `legacy_plan_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `reconciliation.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `historical_record_preservation.rs`, `legacy_classification_mapping.rs`, `legacy_employee_identity_mapping.rs`, `legacy_enrolment_mapping.rs`, `legacy_entitlement_reconstruction.rs`, `legacy_leave_mapping.rs`, `legacy_leave_quantity_conversion.rs`, `legacy_plan_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
pinned legacy payroll and HR evidence
   ↓
Src Migration module boundary
   ↓
approved migration gate
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `MigrationBlocked`, `UnknownUnit`, `IdentityUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `LegacyId`, `Scope`, `SourceEdition`, `ExactOriginalValue`, `UnitBasis`, `MappingEdition`, `Cutoff`, `VerificationState`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two legacy balances of 1.75 are described with different or absent units. This does not prove equality; cutover blocks the ambiguous record and the legacy route remains active. In a synthetic composition fixture, import each previously qualified child (`cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `historical_record_preservation.rs`, `legacy_classification_mapping.rs`, `legacy_employee_identity_mapping.rs`, `legacy_enrolment_mapping.rs`, `legacy_entitlement_reconstruction.rs`, `legacy_leave_mapping.rs`, `legacy_leave_quantity_conversion.rs`, `legacy_plan_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
