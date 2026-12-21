<!-- Src Classification Financial module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named financial module interfaces, including `bills_receivable.rs`, `dividend_receivable_binding.rs`, `interest_receivable.rs`, `lease_receivable_binding.rs`, `loan_receivable_binding.rs`, `notes_receivable.rs`. The pinned owner design declares `src/classification/financial/mod.rs` at line 600.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Expose declared child interfaces: `bills_receivable.rs`, `dividend_receivable_binding.rs`, `interest_receivable.rs`, `lease_receivable_binding.rs`, `loan_receivable_binding.rs`, `notes_receivable.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `bills_receivable.rs`, `dividend_receivable_binding.rs`, `interest_receivable.rs`, `lease_receivable_binding.rs`, `loan_receivable_binding.rs`, `notes_receivable.rs`. Importing the group dispatches no work.

# Integration

~~~text
issued documents and qualified source owner decisions
   ↓
Src Classification Financial module boundary
   ↓
scoped open-item register
~~~

# Scalability

No semantic limit is imposed on eligible classification / financial module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it. In a synthetic composition fixture, import each previously qualified child (`bills_receivable.rs`, `dividend_receivable_binding.rs`, `interest_receivable.rs`, `lease_receivable_binding.rs`, `loan_receivable_binding.rs`, `notes_receivable.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
