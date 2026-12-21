<!-- Src Queries interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregate_query.rs`, `committed_snapshot.rs`, `dispute_lookup.rs`, `external_reference_lookup.rs`, `historical_payment_query.rs`, `pagination_binding.rs`, `participant_payment_lookup.rs`, `payment_lookup.rs`, `pending_payment_query.rs`, `provider_payment_lookup.rs`, `refund_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `terminal_lookup.rs`, `terminal_transaction_lookup.rs`, `unreconciled_payment_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2335.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Protect private account data; no disclosure after revocation. Signals are not accusations, authorization, settlement, matching or execution. Legacy labels remain attributed to legacy behavior; unknown, skipped and exact zero are separate. Expose declared child interfaces: `aggregate_query.rs`, `committed_snapshot.rs`, `dispute_lookup.rs`, `external_reference_lookup.rs`, `historical_payment_query.rs`, `pagination_binding.rs`, `participant_payment_lookup.rs`, `payment_lookup.rs`, `pending_payment_query.rs`, `provider_payment_lookup.rs`, `refund_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `terminal_lookup.rs`, `terminal_transaction_lookup.rs`, `unreconciled_payment_query.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `aggregate_query.rs`, `committed_snapshot.rs`, `dispute_lookup.rs`, `external_reference_lookup.rs`, `historical_payment_query.rs`, `pagination_binding.rs`, `participant_payment_lookup.rs`, `payment_lookup.rs`, `pending_payment_query.rs`, `provider_payment_lookup.rs`, `refund_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `terminal_lookup.rs`, `terminal_transaction_lookup.rs`, `unreconciled_payment_query.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
enforced scope and qualified observed payment history
   ↓
Src Queries interface composition
   ↓
authorized analytics, projections and compatibility review
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeDenied`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `GrantRef`, `PolicyEdition`, `Snapshot`, `Coverage`, `ObservedState`, `LegacyRef`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A report shows independently observed receipts and separately unconfirmed legacy settlement labels. Invalid scope returns no protected amounts or existence, and equal totals cannot override incorrect source links at cutover. For this module, compare closure over `aggregate_query.rs`, `committed_snapshot.rs`, `dispute_lookup.rs`, `external_reference_lookup.rs`, `historical_payment_query.rs`, `pagination_binding.rs`, `participant_payment_lookup.rs`, `payment_lookup.rs`, `pending_payment_query.rs`, `provider_payment_lookup.rs`, `refund_lookup.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `terminal_lookup.rs`, `terminal_transaction_lookup.rs`, `unreconciled_payment_query.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
