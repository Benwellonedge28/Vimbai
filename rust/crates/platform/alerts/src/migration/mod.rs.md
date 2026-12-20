<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `historical_evidence_preservation.rs`, `legacy_alert_record.rs`, `legacy_condition.rs`, `legacy_deadline.rs`, `legacy_metadata.rs`, `legacy_scope.rs`, `legacy_status.rs`, `migration_receipt.rs`, `migration_validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2448.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `historical_evidence_preservation.rs`, `legacy_action.rs`, `legacy_alert_record.rs`, `legacy_alert_rule.rs`, `legacy_category.rs`, `legacy_condition.rs`, `legacy_cooldown.rs`, `legacy_deadline.rs`, `legacy_metadata.rs`, `legacy_scope.rs`, `legacy_severity.rs`, `legacy_source.rs`, `legacy_status.rs`, `legacy_threshold.rs`, `legacy_timestamp.rs`, `legacy_trigger_counter.rs`, `legacy_velocity.rs`, `migration_receipt.rs`, `migration_validation.rs`. Importing does not call a provider, dispatch delivery or apply effects. Expose each previously verified child interface only in its declared role: `historical_evidence_preservation.rs`, `legacy_alert_record.rs`, `legacy_condition.rs`, `legacy_deadline.rs`, `legacy_metadata.rs`, `legacy_scope.rs`, `legacy_status.rs`, `migration_receipt.rs`, `migration_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Src Migration module boundary
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have equal alert counts but one migration target points to another tenant. Block cutover and keep simulated metrics separate from observed events. In a synthetic composition fixture, import each previously qualified child (`historical_evidence_preservation.rs`, `legacy_alert_record.rs`, `legacy_condition.rs`, `legacy_deadline.rs`, `legacy_metadata.rs`, `legacy_scope.rs`, `legacy_status.rs`, `migration_receipt.rs`, `migration_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
