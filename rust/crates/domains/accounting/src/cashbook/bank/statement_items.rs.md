<!-- Accounting statement items contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the statement items contract for Accounting `cashbook/bank`. The planned target `src/cashbook/bank/statement_items.rs` appears in the pinned master at source line 1050.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

# Invariants

Preserve qualifying owner identity, currency, period, source linkage and unmatched remainder. No arbitrary first match. Internal settlement status, Bank statement arrival and applied ledger result are independent. Keep statement items attached to the named cashbook / bank record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
bank, subledger, scoped ledger receipts and qualified counterparties
   ↓
Accounting statement items contract
   ↓
Accounting reconciliation and exception review
~~~

# Scalability

No semantic limit is imposed on eligible statement items work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `CurrencyMismatch`, `AdjustmentUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementLineId`, `SourceEntryId`, `Currency`, `Scope`, `SnapshotId`, `MatchStatus`, `AdjustmentRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two USD 30 statement rows share a reference. Do not match the first automatically, and do not treat an unqualified USD 30 observation as applied or posted. Separate synthetic fixture: For statement items, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
