<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `legacy_activity_budget_api.rs`, `legacy_activity_budget_migration.rs`, `legacy_appropriation_api.rs`, `legacy_appropriation_migration.rs`, `legacy_budget_api.rs`, `legacy_budget_line_migration.rs`, `legacy_budget_migration.rs`, `legacy_commitment_migration.rs`, `legacy_forecast_api.rs`, `legacy_master_budget_api.rs`, `legacy_master_budget_migration.rs`, `legacy_model_migration.rs`, `legacy_profit_loss_api.rs`, `legacy_profit_loss_migration.rs`, `legacy_record_mapping.rs`, `legacy_rolling_forecast_migration.rs`, `legacy_scenario_api.rs`, `legacy_scenario_migration.rs`, `legacy_sensitivity_api.rs`, `legacy_sensitivity_migration.rs`, `legacy_zero_based_api.rs`, `legacy_zero_based_budget_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `numerical_precision_migration.rs`, `placeholder_forecast_detection.rs`, `rollback.rs`, `schema_compatibility.rs`, `synthetic_actual_detection.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2909.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Expose declared child interfaces: `cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `legacy_activity_budget_api.rs`, `legacy_activity_budget_migration.rs`, `legacy_appropriation_api.rs`, `legacy_appropriation_migration.rs`, `legacy_budget_api.rs`, `legacy_budget_line_migration.rs`, `legacy_budget_migration.rs`, `legacy_commitment_migration.rs`, `legacy_forecast_api.rs`, `legacy_master_budget_api.rs`, `legacy_master_budget_migration.rs`, `legacy_model_migration.rs`, `legacy_profit_loss_api.rs`, `legacy_profit_loss_migration.rs`, `legacy_record_mapping.rs`, `legacy_rolling_forecast_migration.rs`, `legacy_scenario_api.rs`, `legacy_scenario_migration.rs`, `legacy_sensitivity_api.rs`, `legacy_sensitivity_migration.rs`, `legacy_zero_based_api.rs`, `legacy_zero_based_budget_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `numerical_precision_migration.rs`, `placeholder_forecast_detection.rs`, `rollback.rs`, `schema_compatibility.rs`, `synthetic_actual_detection.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `legacy_activity_budget_api.rs`, `legacy_activity_budget_migration.rs`, `legacy_appropriation_api.rs`, `legacy_appropriation_migration.rs`, `legacy_budget_api.rs`, `legacy_budget_line_migration.rs`, `legacy_budget_migration.rs`, `legacy_commitment_migration.rs`, `legacy_forecast_api.rs`, `legacy_master_budget_api.rs`, `legacy_master_budget_migration.rs`, `legacy_model_migration.rs`, `legacy_profit_loss_api.rs`, `legacy_profit_loss_migration.rs`, `legacy_record_mapping.rs`, `legacy_rolling_forecast_migration.rs`, `legacy_scenario_api.rs`, `legacy_scenario_migration.rs`, `legacy_sensitivity_api.rs`, `legacy_sensitivity_migration.rs`, `legacy_zero_based_api.rs`, `legacy_zero_based_budget_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `numerical_precision_migration.rs`, `placeholder_forecast_detection.rs`, `rollback.rs`, `schema_compatibility.rs`, `synthetic_actual_detection.rs`. Importing the group dispatches no work.

# Integration

~~~text
legacy and qualified original records
   ↓
Src Migration module boundary
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. In a synthetic composition fixture, import each previously qualified child (`cutover.rs`, `deprecation.rs`, `historical_preservation.rs`, `legacy_activity_budget_api.rs`, `legacy_activity_budget_migration.rs`, `legacy_appropriation_api.rs`, `legacy_appropriation_migration.rs`, `legacy_budget_api.rs`, `legacy_budget_line_migration.rs`, `legacy_budget_migration.rs`, `legacy_commitment_migration.rs`, `legacy_forecast_api.rs`, `legacy_master_budget_api.rs`, `legacy_master_budget_migration.rs`, `legacy_model_migration.rs`, `legacy_profit_loss_api.rs`, `legacy_profit_loss_migration.rs`, `legacy_record_mapping.rs`, `legacy_rolling_forecast_migration.rs`, `legacy_scenario_api.rs`, `legacy_scenario_migration.rs`, `legacy_sensitivity_api.rs`, `legacy_sensitivity_migration.rs`, `legacy_zero_based_api.rs`, `legacy_zero_based_budget_migration.rs`, `migration_evidence.rs`, `migration_plan.rs`, `migration_validation.rs`, `numerical_precision_migration.rs`, `placeholder_forecast_detection.rs`, `rollback.rs`, `schema_compatibility.rs`, `synthetic_actual_detection.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
