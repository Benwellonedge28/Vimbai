# Ownership

This file owns the recipients / protection module surface contract for Notifications `recipients/protection`. The planned target `src/recipients/protection/mod.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 680.

Exact planned placement: [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 680; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Expose only declared child interfaces: `recipient_deduplication.rs`, `recipient_disclosure.rs`, `recipient_impersonation_guard.rs`, `recipient_privacy.rs`, `recipient_scope_guard.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Recipient protection metadata facade retains independently qualified scoped recipient references and disclosure status, not an inferred authority from matching contact labels. Direct child contracts: `recipient_deduplication.rs`, `recipient_disclosure.rs`, `recipient_impersonation_guard.rs`, `recipient_privacy.rs`, `recipient_scope_guard.rs`.

# Integration

```text
current consent, authorization and channel policies
   ↓
recipients / protection module surface
   ↓
recipient-qualified notification disclosure
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible recipients / protection module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock recipient R1 and R2 same display label, R1 approved for local draft descriptor and R2 denied. Return only R1 allowed metadata and do not send.

Apply [P](../../../NOTIFICATIONS-ACCEPTANCE-155.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
