# Ownership

This file owns the cash management / accounts module surface contract for Treasury `cash_management/accounts`. The planned target `src/cash_management/accounts/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 279.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 279 for `rust/crates/domains/treasury/src/cash_management/accounts/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `account_closure.rs`, `account_reference.rs`, `account_register.rs`, `account_status.rs`, `cash_account.rs`, `collection_account.rs`, `disbursement_account.rs`, `investment_account_reference.rs`, `operating_account.rs`, `reserve_account.rs`, `restricted_account.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: account-reference catalogue separates one account ID from its label and preserves status/closure as read-only metadata; direct owner interfaces are exactly cash_account.rs, account_register.rs, account_reference.rs, operating_account.rs, reserve_account.rs, investment_account_reference.rs, restricted_account.rs, collection_account.rs, disbursement_account.rs, account_status.rs, account_closure.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `account_closure.rs.md`, `account_reference.rs.md`, `account_register.rs.md`, `account_status.rs.md`, `cash_account.rs.md`, `collection_account.rs.md`, `disbursement_account.rs.md`, `investment_account_reference.rs.md`, `operating_account.rs.md`, `reserve_account.rs.md`, `restricted_account.rs.md`.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
cash management / accounts module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible cash management / accounts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two fictional accounts share label Cash but have IDs A and B, only A is marked closed; facade returns both scoped references with distinct statuses and no bank operation.

Case trace: [l](../../../TREASURY-ACCEPTANCE-157.md#l).

Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
