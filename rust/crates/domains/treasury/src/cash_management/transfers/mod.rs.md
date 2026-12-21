# Ownership

This file owns the cash management / transfers module surface contract for Treasury `cash_management/transfers`. The planned target `src/cash_management/transfers/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 316.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 316 for `rust/crates/domains/treasury/src/cash_management/transfers/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `cross_currency_transfer.rs`, `intercompany_transfer.rs`, `internal_transfer.rs`, `transfer_approval.rs`, `transfer_cancellation.rs`, `transfer_confirmation.rs`, `transfer_failure.rs`, `transfer_reconciliation.rs`, `transfer_request.rs`, `transfer_reservation.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: transfer plan references are distinct from settled transfer records; facade never issues a transfer; direct owner interfaces are exactly transfer_request.rs, internal_transfer.rs, intercompany_transfer.rs, cross_currency_transfer.rs, transfer_reservation.rs, transfer_approval.rs, transfer_confirmation.rs, transfer_failure.rs, transfer_cancellation.rs, transfer_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `cross_currency_transfer.rs.md`, `intercompany_transfer.rs.md`, `internal_transfer.rs.md`, `transfer_approval.rs.md`, `transfer_cancellation.rs.md`, `transfer_confirmation.rs.md`, `transfer_failure.rs.md`, `transfer_reconciliation.rs.md`, `transfer_request.rs.md`, `transfer_reservation.rs.md`.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
cash management / transfers module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible cash management / transfers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture transfer T has draft status and a matching amount in an imported observation for another transfer U; T remains a draft, and no owner write occurs.

Case trace: [l](../../../TREASURY-ACCEPTANCE-157.md#l).

Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
