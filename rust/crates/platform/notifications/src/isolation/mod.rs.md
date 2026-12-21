# Ownership

This file owns the isolation module surface contract for Notifications `isolation`. The planned target `src/isolation/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2175.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2175; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Expose only declared child interfaces: `book_scope_binding.rs`, `department_scope_binding.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_scope_binding.rs`, `personal_scope_binding.rs`, `platform_scope_binding.rs`, `resource_isolation_binding.rs`, `scoped_delivery_repository.rs`, `scoped_inbox_repository.rs`, `scoped_notification_repository.rs`, `scoped_statistics.rs`, `tenant_scope_binding.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Notification metadata isolation facade preserves exact Book, department and recipient scopes plus independent current permission, excluding hints about denied inbox records. Direct child contracts: `book_scope_binding.rs`, `department_scope_binding.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_scope_binding.rs`, `personal_scope_binding.rs`, `platform_scope_binding.rs`, `resource_isolation_binding.rs`, `scoped_delivery_repository.rs`, `scoped_inbox_repository.rs`, `scoped_notification_repository.rs`, `scoped_statistics.rs`, `tenant_scope_binding.rs`.

# Integration

```text
current consent, authorization and channel policies
   ↓
isolation module surface
   ↓
recipient-qualified notification disclosure
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible isolation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock B1 inbox has two permitted notices and B2 one denied. Return B1 two only and no B2 label or count.

Apply [P](../../NOTIFICATIONS-ACCEPTANCE-155.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
