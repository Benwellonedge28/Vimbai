<!-- Receivables subscription receivable binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the subscription receivable binding contract for Receivables `billing/recurring`. The planned target `src/billing/recurring/subscription_receivable_binding.rs` appears in the pinned master at source line 922.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no communication, payment execution, credit decision, or financial effect.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Carry subscription receivable binding with the exact named billing / recurring record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
issued documents and qualified source owner decisions
   ↓
Receivables subscription receivable binding contract
   ↓
scoped open-item register
~~~

# Scalability

No semantic limit is imposed on eligible subscription receivable binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it. Verify the subscription receivable binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
