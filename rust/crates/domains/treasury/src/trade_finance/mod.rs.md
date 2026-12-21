# Ownership

This file owns the trade finance module surface contract for Treasury `trade_finance`. The planned target `src/trade_finance/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 677.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep offered limit, borrowing authority, draw, disbursement and debt service separately evidenced. No payment, order, draw, pledge or settlement execution. Finance costs require existing owner basis; do not assume release of collateral from expected repayment. Expose declared child interfaces: `bank_guarantee_reference.rs`, `invoice_financing_reference.rs`, `letter_of_credit_reference.rs`, `supply_chain_financing.rs`, `trade_finance_monitoring.rs`, `trade_finance_reference.rs`, `trade_funding_requirement.rs`. Import is inert and cannot approve or move money.

Facade links letter_of_credit_reference, bank_guarantee_reference and funding requirements without treating a financing instrument as an accepted receipt.

# Integration

```text
qualified liabilities, facility and instrument evidence
   ↓
trade finance module surface
   ↓
non-executing debt and funding plan review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible trade finance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ExposureUnverified`, `TermsStale`, `SettlementMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FacilityId`, `InstrumentRef`, `AuthorityRef`, `DrawStatus`, `Amount`, `Currency`, `ServiceDate`, `SettlementEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD1000 letter of credit reference with USD200 documented draw displays two facts; USD800 notional difference is not cash or new authority.

Apply [M](../../TREASURY-ACCEPTANCE-157.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
