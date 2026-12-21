<!-- Result completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the result contract for Npo `src`. The pinned owner design declares `src/result.rs` at line 2638.

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. For result, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it.

# Integration

~~~text
authorized organisation charter, membership and tenant facts
   ↓
Result completeness evidence
   ↓
NPO registry and duty review
~~~

# Scalability

No semantic limit is imposed on eligible result work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `ApprovalStale`, `OrganisationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `charter_edition`, `approval_ref`, `effective_interval` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
