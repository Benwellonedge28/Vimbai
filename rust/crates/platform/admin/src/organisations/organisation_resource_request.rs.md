<!-- Organisations / organisation resource request; planned design only, no implementation claimed. -->

# Ownership

This file owns the organisation resource request contract for Admin `organisations`. The planned target `src/organisations/organisation_resource_request.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 800.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. For organisation resource request, use scoped operational budgets and controlled continuation. Pressure cannot grant access, drop durable work or change business semantics. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
verified actor and scoped administrative intent
   ↓
Organisations / organisation resource request
   ↓
authority owner and request review
~~~

# Scalability

No semantic limit is imposed on eligible organisation resource request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/organisations/organisation_resource_request.rs, use an isolated fixture for this contract: For organisation resource request, use scoped operational budgets and controlled continuation. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
