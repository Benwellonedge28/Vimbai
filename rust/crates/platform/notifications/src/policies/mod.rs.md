# Ownership

This file owns the policies module surface contract for Notifications `policies`. The planned target `src/policies/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2790.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Expose only declared child interfaces: `attention/`, `communication/`, `governance/`, `notification_policy.rs`, `policy_registry.rs`, `policy_resolution.rs`, `policy_validation.rs`, `policy_version.rs`, `reliability/`. Import does not render, publish, transmit or grant access.

Distinguish attention, communication, governance and reliability policy editions in all read projections.

# Integration

```text
current consent, authorization and channel policies
   ↓
policies module surface
   ↓
recipient-qualified notification disclosure
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible policies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A projection names attention P1 and reliability P2; missing governance reference is explicit rather than inferred.

Apply [P](../../NOTIFICATIONS-ACCEPTANCE-155.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
