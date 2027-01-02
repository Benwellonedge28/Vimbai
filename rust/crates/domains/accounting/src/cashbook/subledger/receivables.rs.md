<!-- Accounting receivables contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the receivables contract for Accounting `cashbook/subledger`. The planned target `src/cashbook/subledger/receivables.rs` appears in the pinned master at source line 1057.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

# Invariants

Preserve qualifying owner identity, currency, period, source linkage and unmatched remainder. No arbitrary first match. Internal settlement status, Bank statement arrival and applied ledger result are independent. Keep receivables attached to the named cashbook / subledger record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
bank, subledger, scoped ledger receipts and qualified counterparties
   ↓
Accounting receivables contract
   ↓
Accounting reconciliation and exception review
~~~

# Scalability

No semantic limit is imposed on eligible receivables work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `CurrencyMismatch`, `AdjustmentUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementLineId`, `SourceEntryId`, `Currency`, `Scope`, `SnapshotId`, `MatchStatus`, `AdjustmentRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two USD 30 statement rows share a reference. Do not match the first automatically, and do not treat an unqualified USD 30 observation as applied or posted. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped receivables evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `cashbook/subledger/receivables.rs`. Tested by `cash_applies_to_the_payers_own_invoice`.
