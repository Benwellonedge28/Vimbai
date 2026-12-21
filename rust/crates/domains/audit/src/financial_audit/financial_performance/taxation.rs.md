<!-- Taxation; planned design only, no implementation claimed. -->

# Ownership

This file owns the taxation contract within Audit `financial_audit/financial_performance`. Planned target `src/financial_audit/financial_performance/taxation.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1783. The pinned owner design declares `src/financial_audit/financial_performance/taxation.rs` at line 1783.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Keep the taxation value attached to the qualified financial audit / financial performance work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
Accounting, Ledger Services and financial evidence owners
   ↓
Taxation
   ↓
financial assurance review
~~~

# Scalability

No semantic limit is imposed on eligible taxation inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReceiptMissing`, `UnreconciledEvidence`, `UnknownCutoff`, `UnverifiedAdjustment`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two USD 100 journal references balance but are swapped between two accounts. Amounts agree but assertion fails; an approved adjustment without independent posting evidence is unposted. In the taxation projection verify: Reconcile original qualified source identity, account and exact currency/amount. No owner state changes when inspecting the result.
