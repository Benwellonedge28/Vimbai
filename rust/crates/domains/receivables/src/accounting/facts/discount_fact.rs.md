<!-- Accounting / discount fact; planned design only, no implementation claimed. -->

# Ownership

This file owns the discount fact contract for Receivables `accounting/facts`. The planned target `src/accounting/facts/discount_fact.rs` appears in the [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1936.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money. No protected action is initiated by this companion.

# Invariants

Accounting owns what is recognized; durable posting is verified through Ledger Services. Matching totals alone cannot reconcile mislinked source entries. Read exact owner effects and preserve unresolved residuals without replacing history. Carry discount fact with the exact named accounting / facts record, original scope and owner status. Do not infer commitment, authority or verified cash from a label. An observation remains unapplied until qualified by its owner; a promise, dispute or equal total cannot reduce the verified open amount. No funds movement here.

# Integration

~~~text
qualified receivable facts and Accounting and Ledger Services evidence
   ↓
Accounting / discount fact
   ↓
reconciled recognition and source measurements
~~~

# Scalability

No semantic limit is imposed on eligible discount fact work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnreconciledSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `JournalIntentRef`, `PostingReceipt`, `OperationId`, `OpenItemId`, `Currency`, `Scope`, `SourceRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Carry discount fact with the exact named accounting / facts record, original scope and owner status. The latter must retain prior qualified state and cannot grant authority. Replace only the quoted or rule edition and keep the reported amount equal; the new approval cannot be inherited and past issued amounts remain unchanged.
