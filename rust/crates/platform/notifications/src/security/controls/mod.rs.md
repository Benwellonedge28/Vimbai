# Ownership

This file owns the security / controls module surface contract for Notifications `security/controls`. The planned target `src/security/controls/mod.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 2114.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:2114](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L2114).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Expose only declared child interfaces: `abac_binding.rs`, `cross_scope_guard.rs`, `malicious_link_guard.rs`, `phishing_guard.rs`, `producer_impersonation_guard.rs`, `rbac_binding.rs`, `recipient_impersonation_guard.rs`, `replay_guard.rs`, `spam_guard.rs`, `template_injection_guard.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** Controls facade declares local guarded-request and independent qualification references. Invalid or unknown owner result blocks rendering or release; import performs no security or network action. Direct owner-local child contracts: `abac_binding.rs.md`, `cross_scope_guard.rs.md`, `malicious_link_guard.rs.md`, `phishing_guard.rs.md`, `producer_impersonation_guard.rs.md`, `rbac_binding.rs.md`, `recipient_impersonation_guard.rs.md`, `replay_guard.rs.md`, `spam_guard.rs.md`, `template_injection_guard.rs.md`.

# Integration

```text
current consent, authorization and channel policies
   ↓
security / controls module surface
   ↓
recipient-qualified notification disclosure
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible security / controls module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P](../../../NOTIFICATIONS-ACCEPTANCE-155.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Mock notice with unresolved link safety and missing scope qualification. Report withheld, no target contact or delivery.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
