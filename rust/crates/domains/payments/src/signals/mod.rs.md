# Ownership

This file owns the signals module surface contract for Payments `signals`. The planned target `src/signals/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2135.

Exact repository placement verified against [pinned master](../../PAYMENTS-DESIGN.md) line 2135 for `rust/crates/domains/payments/src/signals/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Expose declared child interfaces: `delayed_settlement_signal.rs`, `duplicate_payment_signal.rs`, `increasing_fee_signal.rs`, `intelligence_binding.rs`, `missing_payment_signal.rs`, `provider_failure_signal.rs`, `recurring_payment_change_signal.rs`, `terminal_discrepancy_signal.rs`, `unreconciled_payment_signal.rs`, `unusual_chargeback_signal.rs`, `unusual_refund_signal.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: signal catalogue shows opaque observation references and owner review status independently from commitment; direct owner interfaces are exactly delayed_settlement_signal.rs, missing_payment_signal.rs, duplicate_payment_signal.rs, increasing_fee_signal.rs, unusual_refund_signal.rs, unusual_chargeback_signal.rs, provider_failure_signal.rs, terminal_discrepancy_signal.rs, unreconciled_payment_signal.rs, recurring_payment_change_signal.rs, intelligence_binding.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `delayed_settlement_signal.rs.md`, `duplicate_payment_signal.rs.md`, `increasing_fee_signal.rs.md`, `intelligence_binding.rs.md`, `missing_payment_signal.rs.md`, `provider_failure_signal.rs.md`, `recurring_payment_change_signal.rs.md`, `terminal_discrepancy_signal.rs.md`, `unreconciled_payment_signal.rs.md`, `unusual_chargeback_signal.rs.md`, `unusual_refund_signal.rs.md`.

# Integration

```text
enforced scope and qualified observed payment history
   ↓
signals module surface
   ↓
authorized analytics, projections and compatibility review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible signals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeDenied`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `GrantRef`, `PolicyEdition`, `Snapshot`, `Coverage`, `ObservedState`, `LegacyRef`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two signal rows share display category but one is unresolved and one reviewed; return separate original references without effect.

Case trace: [u](../../PAYMENTS-ACCEPTANCE-158.md#u).

Apply [U](../../PAYMENTS-ACCEPTANCE-158.md#u) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
