<!-- Admin configuration override merge; planned design only, no implementation claimed. -->

# Ownership

This file owns the configuration override merge contract for Admin `overrides/configuration`. The planned target `src/overrides/configuration/configuration_override_merge.rs` appears in the pinned master at source line 1364.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Keep base, tenant, Book and user settings distinct; overrides affect only explicit fields and cannot grant security rights. Resolve provider readiness separately and stage dependency conflicts. For configuration override merge, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

# Integration

~~~text
reviewed catalogue and effective scoped settings
   ↓
Admin configuration override merge
   ↓
admin configuration publication
~~~

# Scalability

No semantic limit is imposed on eligible configuration override merge work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnresolved`, `OverrideOutOfScope`, `ConflictRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `feature_id`, `configuration_revision`, `precedence_ref`, `dependency_refs`, `requested_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A user-only flag change does not alter organisation settings. A beta dependency cannot silently enable a capability that needs an approved ready provider. Separately verify this configuration override merge read model reports unavailable rather than making an unqualified owner result appear complete.
