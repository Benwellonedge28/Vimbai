<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `account_mapping.rs`, `budget_classification_mapping.rs`, `budget_interchange_profile.rs`, `compatibility_assessment.rs`, `currency_mapping.rs`, `dimension_mapping.rs`, `fiscal_period_mapping.rs`, `public_budget_mapping.rs`, `standard_version_reference.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 2817.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Expose declared child interfaces: `account_mapping.rs`, `budget_classification_mapping.rs`, `budget_interchange_profile.rs`, `compatibility_assessment.rs`, `currency_mapping.rs`, `dimension_mapping.rs`, `fiscal_period_mapping.rs`, `public_budget_mapping.rs`, `standard_version_reference.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `account_mapping.rs`, `budget_classification_mapping.rs`, `budget_interchange_profile.rs`, `compatibility_assessment.rs`, `currency_mapping.rs`, `dimension_mapping.rs`, `fiscal_period_mapping.rs`, `public_budget_mapping.rs`, `standard_version_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
legacy and qualified original records
   ↓
Src Interoperability module boundary
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. In a synthetic composition fixture, import each previously qualified child (`account_mapping.rs`, `budget_classification_mapping.rs`, `budget_interchange_profile.rs`, `compatibility_assessment.rs`, `currency_mapping.rs`, `dimension_mapping.rs`, `fiscal_period_mapping.rs`, `public_budget_mapping.rs`, `standard_version_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
