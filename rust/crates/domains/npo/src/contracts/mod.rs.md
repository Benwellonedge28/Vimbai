<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `accounting_provider.rs`, `asset_provider.rs`, `budget_provider.rs`, `commands.rs`, `evidence_provider.rs`, `identity_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 413.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. Expose the mapped local interfaces: `accounting_provider.rs`, `asset_provider.rs`, `budget_provider.rs`, `commands.rs`, `evidence_provider.rs`, `identity_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `accounting_provider.rs`, `asset_provider.rs`, `budget_provider.rs`, `commands.rs`, `evidence_provider.rs`, `identity_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized organisation charter, membership and tenant facts
   ↓
Src Contracts composition boundary
   ↓
NPO registry and duty review
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `ApprovalStale`, `OrganisationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history. Exercise the composition with the verified neighboring interfaces `accounting_provider.rs`, `asset_provider.rs`, `budget_provider.rs`, `commands.rs`, `evidence_provider.rs`, `identity_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
