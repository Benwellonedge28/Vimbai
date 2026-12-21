# Ownership

This file owns the authenticated producer binding contract for Notifications `security`. The planned target `src/security/authenticated_producer_binding.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2099.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:2099](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L2099).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Carry authenticated producer binding with the exact qualified security record. Do not infer another scope, source revision or owner outcome.

**File-specific invariant:** Producer binding consumes opaque source-owner result for exact producer and notice descriptor. Missing or invalid qualification keeps notice unqualified. No credential processing owned.

# Integration

```text
current consent, authorization and channel policies
   ↓
authenticated producer binding
   ↓
recipient-qualified notification disclosure
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible authenticated producer binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Stub producer verifier reports Invalid for candidate P2; prior P1 accepted. P2 refused and P1 unchanged.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
