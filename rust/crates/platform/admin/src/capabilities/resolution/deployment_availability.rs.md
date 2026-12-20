<!-- Deployment Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns the deployment availability contract for Admin `capabilities/resolution`. The pinned owner design declares `src/capabilities/resolution/deployment_availability.rs` at line 935.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Keep base, tenant, Book and user settings distinct; overrides affect only explicit fields and cannot grant security rights. Resolve provider readiness separately and stage dependency conflicts. For deployment availability, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

# Integration

~~~text
reviewed catalogue and effective scoped settings
   ↓
Deployment Availability
   ↓
admin configuration publication
~~~

# Scalability

No semantic limit is imposed on eligible deployment availability work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnresolved`, `OverrideOutOfScope`, `ConflictRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `feature_id`, `configuration_revision`, `precedence_ref`, `dependency_refs`, `requested_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A user-only flag change does not alter organisation settings. A beta dependency cannot silently enable a capability that needs an approved ready provider. At the deployment availability boundary, verify that for deployment availability, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Record unfinished coverage separately.
