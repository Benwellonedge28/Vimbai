<!-- Reporting statement of financial position contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the statement of financial position contract for Reporting `financial/position`. The planned target `src/financial/position/statement_of_financial_position.rs` appears in the pinned master at source line 1033.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Accounting owns recognition, Ledger Services durable posting evidence, and Treasury settlement references. Convey independently qualified results; report generation never changes a journal, settlement or accounting policy. Carry statement of financial position with the exact qualified financial / position record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
Accounting, Ledger Services and independently qualified tax/Treasury evidence
   ↓
Reporting statement of financial position contract
   ↓
financial reporting review
~~~

# Scalability

No semantic limit is imposed on eligible statement of financial position work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StatementUnavailable`, `ReceiptMissing`, `ReconciliationFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `StatementEdition`, `OwnerRef`, `LedgerReceiptRef`, `Scope`, `ExactAmount`, `Currency`, `Period`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Reports compare USD 100 posted and USD 25 pending separately. Two equal-valued journals swapped across entities fail reconciliation even when totals balance. Verify the statement of financial position result tracks its own scoped evidence; an unavailable owner result stays unresolved.
