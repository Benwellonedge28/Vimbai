<!-- Cashbook subledger; planned design only, no implementation claimed. -->

# Ownership

This file owns the cashbook subledger module public surface, including assets.rs, inventory.rs, payables.rs, payroll.rs, receivables.rs, tax.rs. The pinned owner design declares `src/cashbook/subledger/mod.rs` at line 1056.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment.

# Invariants

Preserve qualifying owner identity, currency, period, source linkage and unmatched remainder. No arbitrary first match. Internal settlement status, Bank statement arrival and applied ledger result are independent. Expose declared child interfaces: `assets.rs`, `inventory.rs`, `payables.rs`, `payroll.rs`, `receivables.rs`, `tax.rs`. Importing them does not authorize a mutation.

# Integration

~~~text
bank, subledger, scoped ledger receipts and qualified counterparties
   ↓
Cashbook subledger
   ↓
Accounting reconciliation and exception review
~~~

# Scalability

No semantic limit is imposed on eligible cashbook / subledger module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `CurrencyMismatch`, `AdjustmentUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementLineId`, `SourceEntryId`, `Currency`, `Scope`, `SnapshotId`, `MatchStatus`, `AdjustmentRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two USD 30 statement rows share a reference. Do not match the first automatically, and do not treat an unqualified USD 30 observation as applied or posted. For cashbook subledger, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for assets.rs, inventory.rs, payables.rs, payroll.rs, receivables.rs, tax.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.

## As built, 2027-01-02

Built in `cashbook/subledger.rs`. Tested by `what_is_not_applied_stays_visible`.
