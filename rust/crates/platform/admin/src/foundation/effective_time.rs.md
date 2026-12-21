<!-- Foundation / effective time; planned design only, no implementation claimed. -->

# Ownership

This file owns the effective time contract for Admin `foundation`. The planned target `src/foundation/effective_time.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 526.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. For effective time, bind the foundation interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
verified actor and scoped administrative intent
   ↓
Foundation / effective time
   ↓
authority owner and request review
~~~

# Scalability

No semantic limit is imposed on eligible effective time work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/foundation/effective_time.rs, use an isolated fixture for this contract: For effective time, bind the foundation interface to an approved scope and edition. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
