# Ownership

This file owns the migration module surface contract for Payments `migration`. The planned target `src/migration/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2406.


Exact planned placement: [pinned master](../../PAYMENTS-DESIGN.md) at source line 2406; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Expose declared child interfaces: `ledger_link_reconciliation.rs`, `legacy_amount_conversion.rs`, `legacy_device_status.rs`, `legacy_inventory_reconciliation.rs`, `legacy_journal_reference.rs`, `legacy_payment_details.rs`, `legacy_payment_method.rs`, `legacy_pos_device.rs`, `legacy_pos_transaction.rs`, `legacy_provider_mapping.rs`, `legacy_record_limit.rs`, `legacy_sync_status.rs`, `legacy_timestamp.rs`, `legacy_transaction_kind.rs`, `migration_receipt.rs`, `migration_validation.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Preserve the exact legacy payment identity, timestamp, sync status and independently linked ledger reference without upgrading imported labels to proof.

# Integration

```text
enforced scope and qualified observed payment history
   ↓
migration module surface
   ↓
authorized analytics, projections and compatibility review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeDenied`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `GrantRef`, `PolicyEdition`, `Snapshot`, `Coverage`, `ObservedState`, `LegacyRef`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Two synthetic legacy entries share a display reference but differ by record ID; migration retains both and flags an unresolved ledger link if absent.

Apply [U](../../PAYMENTS-ACCEPTANCE-158.md#u) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
