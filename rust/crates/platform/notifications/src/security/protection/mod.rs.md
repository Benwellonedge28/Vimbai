# Ownership

This file owns the security / protection module surface contract for Notifications `security/protection`. The planned target `src/security/protection/mod.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 2127.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:2127](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L2127).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Expose only declared child interfaces: `callback_verification_binding.rs`, `encryption_binding.rs`, `integrity_binding.rs`, `secret_reference_binding.rs`, `security_evidence.rs`, `signature_binding.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** Protection facade declares local opaque verification-reference and content protection observation contracts. Missing matching independent result withholds contents; import processes no secrets/signatures or network actions. Direct owner-local child contracts: `callback_verification_binding.rs.md`, `encryption_binding.rs.md`, `integrity_binding.rs.md`, `secret_reference_binding.rs.md`, `security_evidence.rs.md`, `signature_binding.rs.md`.

# Integration

```text
current consent, authorization and channel policies
   ↓
security / protection module surface
   ↓
recipient-qualified notification disclosure
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible security / protection module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture notice N2 has protection observation N1 only. Facade reports mismatch and N2 withheld without releasing payload.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
