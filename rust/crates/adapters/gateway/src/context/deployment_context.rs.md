<!-- Deployment context; planned design only, no implementation claimed. -->

# Ownership

This file owns the deployment context contract for Gateway `context`. The pinned owner design declares `src/context/deployment_context.rs` at line 1049.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Deployment context is scoped observed edition and active status; installed asset presence does not establish a ready deployment. Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. For deployment context, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

# Integration

~~~text
independent authentication, access decisions and scoped policy
   ↓
Deployment context
   ↓
authorized request admission
~~~

# Scalability

No semantic limit is imposed on eligible deployment context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. An authenticated paid user no longer belongs to the requested Book. Refuse the protected request and reveal no protected metadata. Isolated module check: Observe synthetic installed edition V1 and desired inactive V2; retain independent states without showing V2 running.
