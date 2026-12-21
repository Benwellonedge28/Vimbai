<!-- Src Organisation Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `activity_category.rs`, `classification_evidence.rs`, `classification_policy.rs`, `organisation_category.rs`, `sector_classification.rs`. The pinned owner design declares `src/organisation/classification/mod.rs` at line 454.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. Expose the mapped local interfaces: `activity_category.rs`, `classification_evidence.rs`, `classification_policy.rs`, `organisation_category.rs`, `sector_classification.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `activity_category.rs`, `classification_evidence.rs`, `classification_policy.rs`, `organisation_category.rs`, `sector_classification.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized organisation charter, membership and tenant facts
   ↓
Src Organisation Classification module boundary
   ↓
NPO registry and duty review
~~~

# Scalability

No semantic limit is imposed on eligible organisation / classification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `ApprovalStale`, `OrganisationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history. In a synthetic composition fixture, import each previously qualified child (`activity_category.rs`, `classification_evidence.rs`, `classification_policy.rs`, `organisation_category.rs`, `sector_classification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
