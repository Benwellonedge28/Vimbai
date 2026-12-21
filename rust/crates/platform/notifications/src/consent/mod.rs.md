# Ownership

This file owns the consent module surface contract for Notifications `consent`. The planned target `src/consent/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1567.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1555](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1555).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Expose only declared child interfaces: `category_subscription.rs`, `communication_consent.rs`, `communication_eligibility.rs`, `consent_evidence.rs`, `consent_purpose.rs`, `consent_reference.rs`, `consent_scope.rs`, `consent_verification_binding.rs`, `consent_withdrawal_binding.rs`, `mandatory_communication_policy.rs`, `notification_subscription.rs`, `subject_subscription.rs`, `subscription_activation.rs`, `subscription_cancellation.rs`, `subscription_context.rs`, `subscription_history.rs`, `topic_subscription.rs`, `unsubscribe.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** Consent facade exposes owner-local descriptive purpose, scope and evidence interface families, and keeps recorded preference separate from authority and communication outcome. Direct owner-local child contracts: `communication_consent.rs.md`, `communication_eligibility.rs.md`, `consent_evidence.rs.md`, `consent_purpose.rs.md`, `consent_reference.rs.md`, `consent_scope.rs.md`, `consent_verification_binding.rs.md`, `consent_withdrawal_binding.rs.md`, `mandatory_communication_policy.rs.md`.

# Integration

```text
current consent, authorization and channel policies
   ↓
consent module surface
   ↓
recipient-qualified notification disclosure
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible consent module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P](../../NOTIFICATIONS-ACCEPTANCE-155.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic consent records share label but name distinct purpose references and editions; one lacks owner evidence. Report preserves distinct observations and no send, grant or verification is performed.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
