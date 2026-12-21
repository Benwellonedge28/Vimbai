<!-- Open items / committed snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns the committed snapshot contract for Receivables `open_items/projections`. The planned target `src/open_items/projections/committed_snapshot.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 820.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Pin committed snapshot with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
issued documents and qualified source owner decisions
   ↓
Open items / committed snapshot
   ↓
scoped open-item register
~~~

# Scalability

No semantic limit is imposed on eligible committed snapshot work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Pin committed snapshot with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. The latter must retain prior qualified state and cannot grant authority. Omit the final source page or change the cutoff mid-read; assert incomplete or stale instead of a verified zero or complete total.
