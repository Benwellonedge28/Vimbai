<!-- Reporting currency exposure report contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the currency exposure report contract for Reporting `treasury`. The planned target `src/treasury/currency_exposure_report.rs` appears in the pinned master at source line 1248.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Accounting owns recognition, Ledger Services durable posting evidence, and Treasury settlement references. Convey independently qualified results; report generation never changes a journal, settlement or accounting policy. Preserve currency exposure report with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero.

# Integration

~~~text
Accounting, Ledger Services and independently qualified tax/Treasury evidence
   ↓
Reporting currency exposure report contract
   ↓
financial reporting review
~~~

# Scalability

No semantic limit is imposed on eligible currency exposure report work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StatementUnavailable`, `ReceiptMissing`, `ReconciliationFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementEdition`, `OwnerRef`, `LedgerReceiptRef`, `Scope`, `ExactAmount`, `Currency`, `Period`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Reports compare USD 100 posted and USD 25 pending separately. Two equal-valued journals swapped across entities fail reconciliation even when totals balance. Verify the currency exposure report result tracks its own scoped evidence; an unavailable owner result stays unresolved.
