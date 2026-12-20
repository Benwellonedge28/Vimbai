<!-- Credit Terms typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the credit terms contract for Receivables `model`. The pinned owner design declares `src/model/credit_terms.rs` at line 473.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Carry credit terms with the exact named model record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
issued documents and qualified source owner decisions
   ↓
Credit Terms typed evidence
   ↓
scoped open-item register
~~~

# Scalability

No semantic limit is imposed on eligible credit terms work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it. For this typed boundary: Compare exact 12.340001 and 12.340002 in the same approved `Currency`. Preserve their distinct `Amount` values and return unsupported precision explicitly if the edition cannot represent them; never turn missing into zero. Use a local synthetic fixture; observe no source writes.
