<!-- Src Policies Reporting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reporting module interfaces, including `ageing_policy.rs`, `freshness_requirement.rs`, `reconciliation_policy.rs`, `reporting_scope.rs`. The pinned owner design declares `src/policies/reporting/mod.rs` at line 2530.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Expose declared child interfaces: `ageing_policy.rs`, `freshness_requirement.rs`, `reconciliation_policy.rs`, `reporting_scope.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `ageing_policy.rs`, `freshness_requirement.rs`, `reconciliation_policy.rs`, `reporting_scope.rs`. Importing the group dispatches no work.

# Integration

~~~text
current scoped policy editions and qualified owner evidence
   ↓
Src Policies Reporting module boundary
   ↓
approved decision and secure disclosure
~~~

# Scalability

No semantic limit is imposed on eligible policies / reporting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision. In a synthetic composition fixture, import each previously qualified child (`ageing_policy.rs`, `freshness_requirement.rs`, `reconciliation_policy.rs`, `reporting_scope.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
