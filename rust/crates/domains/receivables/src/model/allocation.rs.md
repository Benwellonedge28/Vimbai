<!-- Allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns the allocation contract for Receivables `model`. The pinned owner design declares `src/model/allocation.rs` at line 475.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Allocation binds exact amounts, sign, currency, original account and both source IDs. Resolve through qualified evidence or expose residual and unresolved candidates.

# Integration

~~~text
issued documents and qualified source owner decisions
   ↓
Allocation
   ↓
scoped open-item register
~~~

# Scalability

No semantic limit is imposed on eligible allocation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it. For the allocation boundary, assert the named invariant without changing owner state; record missing coverage separately.
