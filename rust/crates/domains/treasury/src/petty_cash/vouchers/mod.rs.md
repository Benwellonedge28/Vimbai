# Ownership

This file owns the petty cash / vouchers module surface contract for Treasury `petty_cash/vouchers`. The planned target `src/petty_cash/vouchers/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 352.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 352 for `rust/crates/domains/treasury/src/petty_cash/vouchers/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `voucher.rs`, `voucher_approval.rs`, `voucher_cancellation.rs`, `voucher_evidence.rs`, `voucher_payment_reference.rs`, `voucher_request.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: voucher surface cannot treat identical printed number as shared owner receipt; direct owner interfaces are exactly voucher.rs, voucher_request.rs, voucher_approval.rs, voucher_evidence.rs, voucher_payment_reference.rs, voucher_cancellation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `voucher.rs.md`, `voucher_approval.rs.md`, `voucher_cancellation.rs.md`, `voucher_evidence.rs.md`, `voucher_payment_reference.rs.md`, `voucher_request.rs.md`.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
petty cash / vouchers module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible petty cash / vouchers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two voucher records share printed V0001 with different source identities; reader preserves both and flags ambiguous nickname-only query.

Case trace: [l](../../../TREASURY-ACCEPTANCE-157.md#l).

Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
