# Ownership

This file owns the trade finance / instruments module surface contract for Finance `trade_finance/instruments`. The planned target `src/trade_finance/instruments/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 1002.

Exact repository placement verified against [pinned master](../../../FINANCE-DESIGN.md) line 1002 for `rust/crates/domains/finance/src/trade_finance/instruments/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

A finance plan cannot move money; recording a proposed refinancing, fee or arrangement does not settle an obligation. Qualified observations require independently scoped receipts. Expose only the mapped local interfaces: `advance_payment.rs`, `bank_guarantee.rs`, `custom_instrument.rs`, `documentary_collection.rs`, `export_financing.rs`, `factoring.rs`, `forfaiting.rs`, `import_financing.rs`, `letter_of_credit.rs`, `supply_chain_financing.rs`. Importing the module makes no provider call and records no financial effect.

Reconciliation rule: instrument catalogue distinguishes descriptive financing records from external commitment and custody; direct owner interfaces are exactly letter_of_credit.rs, documentary_collection.rs, bank_guarantee.rs, advance_payment.rs, factoring.rs, forfaiting.rs, supply_chain_financing.rs, export_financing.rs, import_financing.rs, custom_instrument.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `advance_payment.rs.md`, `bank_guarantee.rs.md`, `custom_instrument.rs.md`, `documentary_collection.rs.md`, `export_financing.rs.md`, `factoring.rs.md`, `forfaiting.rs.md`, `import_financing.rs.md`, `letter_of_credit.rs.md`, `supply_chain_financing.rs.md`.

# Integration

```text
approved financing terms and verified external records
   ↓
trade finance / instruments module surface
   ↓
Finance scenario review and Treasury observations
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible trade finance / instruments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsIncomplete`, `ReceiptUnverified`, `IncompatibleCurrency`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `financing_edition`, `term_window`, `cash_flow_ref`, `settlement_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two fictional instruments share a nickname but different source IDs and terms; reader preserves both without recording settlement or moving funds.

Case trace: [f03](../../../FINANCE-ACCEPTANCE-166.md#f03).

Apply [F03](../../../FINANCE-ACCEPTANCE-166.md#f03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
