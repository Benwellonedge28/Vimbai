# Ownership

This file owns the instrument masking contract for Payments `privacy`. The planned target `src/privacy/instrument_masking.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1782.

Exact owning design pin: [rust/crates/domains/payments/PAYMENTS-DESIGN.md:1782](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/payments/PAYMENTS-DESIGN.md#L1782).

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Qualify instrument masking against current grant and approved purpose. Denied scopes expose no credentials, protected merchant/party information or existence signals.

**File-specific invariant:** Instrument masking descriptor stores only opaque original record reference and supplied display-policy/representation pointer, no instrument secrets or actual masking operation.

# Integration

```text
enforced scope and qualified observed payment history
   ↓
instrument masking
   ↓
authorized analytics, projections and compatibility review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible instrument masking work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two fictitious instrument-display records cite different opaque representation pointers; reader returns metadata status and no real account or card fields.

Original acceptance trace: `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#u`. This is design qualification only; execution and owner acceptance remain NotRun.
