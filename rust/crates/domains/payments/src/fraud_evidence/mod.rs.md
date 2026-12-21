# Ownership

This file owns the fraud evidence module surface contract for Payments `fraud_evidence`. The planned target `src/fraud_evidence/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1802.

Exact repository placement verified against [pinned master](../../PAYMENTS-DESIGN.md) line 1802 for `rust/crates/domains/payments/src/fraud_evidence/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Expose declared child interfaces: `abnormal_payment_sequence.rs`, `altered_receipt_signal.rs`, `conflicting_provider_event_signal.rs`, `duplicate_payment_signal.rs`, `duplicate_refund_signal.rs`, `excessive_refund_signal.rs`, `incident_binding.rs`, `payment_reference_reuse_signal.rs`, `repeated_failed_payment_signal.rs`, `risk_escalation_binding.rs`, `terminal_identity_conflict.rs`, `unauthorised_device_signal.rs`, `unexpected_fee_signal.rs`, `unexplained_settlement_signal.rs`, `unusual_chargeback_signal.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Reported evidence facade offers original signal references and supplied review metadata only; it does not generate a determination of fraud, initiate a transaction or contact a provider. Exact local direct children: duplicate_payment_signal.rs, duplicate_refund_signal.rs, altered_receipt_signal.rs, conflicting_provider_event_signal.rs, excessive_refund_signal.rs, unexpected_fee_signal.rs, unusual_chargeback_signal.rs, terminal_identity_conflict.rs, unauthorised_device_signal.rs, unexplained_settlement_signal.rs, abnormal_payment_sequence.rs, repeated_failed_payment_signal.rs, payment_reference_reuse_signal.rs, risk_escalation_binding.rs, incident_binding.rs.

Exact direct planned child contracts: `abnormal_payment_sequence.rs.md`, `altered_receipt_signal.rs.md`, `conflicting_provider_event_signal.rs.md`, `duplicate_payment_signal.rs.md`, `duplicate_refund_signal.rs.md`, `excessive_refund_signal.rs.md`, `incident_binding.rs.md`, `payment_reference_reuse_signal.rs.md`, `repeated_failed_payment_signal.rs.md`, `risk_escalation_binding.rs.md`, `terminal_identity_conflict.rs.md`, `unauthorised_device_signal.rs.md`, `unexpected_fee_signal.rs.md`, `unexplained_settlement_signal.rs.md`, `unusual_chargeback_signal.rs.md`.

# Integration

```text
enforced scope and qualified observed payment history
   ↓
fraud evidence module surface
   ↓
authorized analytics, projections and compatibility review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible fraud evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeDenied`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `GrantRef`, `PolicyEdition`, `Snapshot`, `Coverage`, `ObservedState`, `LegacyRef`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock review rows distinguish a provider-event descriptor and refund-review descriptor with independent review IDs, both pending; neither has financial outcome evidence and view leaves it unresolved.

Case trace: [u](../../PAYMENTS-ACCEPTANCE-158.md#u).

Apply [U](../../PAYMENTS-ACCEPTANCE-158.md#u) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
