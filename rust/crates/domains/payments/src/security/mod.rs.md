# Ownership

This file owns the security module surface contract for Payments `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1758.

Exact owning design pin: [rust/crates/domains/payments/PAYMENTS-DESIGN.md:1758](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L1758).

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Expose declared child interfaces: `actor_context_binding.rs`, `book_scope_binding.rs`, `correction_authority_binding.rs`, `device_authority_binding.rs`, `evidence_access_binding.rs`, `export_authorisation.rs`, `organisation_scope_binding.rs`, `payment_access_binding.rs`, `provider_authority_binding.rs`, `refund_authority_binding.rs`, `security_evidence.rs`, `segregation_of_duties.rs`, `sensitive_data_guard.rs`, `settlement_access_binding.rs`. Import is inert and cannot approve or move money.

**File-specific invariant:** Facade exposes scoped original payment, terminal/provider, correction/refund, settlement and supplied review reference descriptors only as independent metadata; import grants no authority and initiates no action. Exact local direct children: actor_context_binding.rs, book_scope_binding.rs, organisation_scope_binding.rs, device_authority_binding.rs, provider_authority_binding.rs, payment_access_binding.rs, evidence_access_binding.rs, settlement_access_binding.rs, refund_authority_binding.rs, correction_authority_binding.rs, segregation_of_duties.rs, sensitive_data_guard.rs, export_authorisation.rs, security_evidence.rs. Direct owner-local child contracts: `actor_context_binding.rs.md`, `book_scope_binding.rs.md`, `correction_authority_binding.rs.md`, `device_authority_binding.rs.md`, `evidence_access_binding.rs.md`, `export_authorisation.rs.md`, `organisation_scope_binding.rs.md`, `payment_access_binding.rs.md`, `provider_authority_binding.rs.md`, `refund_authority_binding.rs.md`, `security_evidence.rs.md`, `segregation_of_duties.rs.md`, `sensitive_data_guard.rs.md`, `settlement_access_binding.rs.md`.

# Integration

```text
enforced scope and qualified observed payment history
   ↓
security module surface
   ↓
authorized analytics, projections and compatibility review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeDenied`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `GrantRef`, `PolicyEdition`, `Snapshot`, `Coverage`, `ObservedState`, `LegacyRef`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [U](../../PAYMENTS-ACCEPTANCE-158.md#u) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy payment and refund review records share label but relate distinct source editions, one lacks review pointer; report independent metadata without executing any payment or authorizing action.

Original acceptance trace: `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#u`. This is design qualification only; execution and owner acceptance remain NotRun.
